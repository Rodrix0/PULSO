"""Muestreo externo, solo lectura. Windows x64, Python 3.14, sin paquetes."""
import ctypes as c
from ctypes import wintypes as w
from pathlib import Path
import sys, json, csv, time, uuid, winreg, re
ROOT=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/'tests/cotidiano'))
import ventanas as v
from ventanas import require,api,ptr,dword,quad,string,sint
OUT=ROOT/'mediciones/Fase3_1'
M=1048576
Q=api(v.K,'QueryPerformanceCounter',sint,ptr)
F=api(v.K,'QueryPerformanceFrequency',sint,ptr)
def timer(fun=Q):
    x=quad()
    require(fun(c.byref(x)),'QPC')
    return x.value
HZ=timer(F)
def power():
    s=v.Energy()
    require(v.sys_power(c.byref(s)) and s.ac==1,'Sin corriente externa')
def settings():
    with winreg.OpenKey(winreg.HKEY_CURRENT_USER,r"Software\Insomniac Games\Marvel's Spider-Man 2\Graphics") as key:
        return dict(winreg.EnumValue(key,i)[:2] for i in range(winreg.QueryInfoKey(key)[1]))
def save(file,rows):
    if not rows:return
    with file.open('w',encoding='utf-8',newline='') as f:
        writer=csv.DictWriter(f,fieldnames=rows[0])
        writer.writeheader()
        writer.writerows(rows)
class Adapter(c.Structure):
    _fields_=[('name',c.c_wchar*128),('vendor',dword),('device',dword),('sub',dword),('revision',dword),
              ('dedicated',quad),('system',quad),('shared',quad),('luid',quad),('flags',dword)]
def adapters():
    def com(obj,slot,*args):
        return c.WINFUNCTYPE(sint,ptr,*args)(c.cast(obj,c.POINTER(c.POINTER(ptr)))[0][slot])
    factory=ptr()
    guid=uuid.UUID('770aae78-f26f-4dba-a829-253c83d1b387').bytes_le
    dx=c.WinDLL('dxgi')
    require(dx.CreateDXGIFactory1(guid,c.byref(factory))==0,'DXGI')
    rows=[]
    for i in range(16):
        a=ptr()
        if com(factory,12,dword,ptr)(factory,i,c.byref(a))!=0:break
        x=Adapter()
        require(com(a,10,ptr)(a,c.byref(x))==0,'GetDesc1')
        if not x.flags&2:
            rows.append(dict(name=x.name,dedicated_MiB=x.dedicated/M,shared_MiB=x.shared/M,luid=f'0x{x.luid&0xffffffff:08X}'))
        com(a,2)(a)
    com(factory,2)(factory)
    return rows

class Nv:
    def __init__(self):
        self.lib=c.WinDLL('nvml.dll')
        self.h=ptr()
        require(self.lib.nvmlInit_v2()==0 and self.lib.nvmlDeviceGetHandleByIndex_v2(0,c.byref(self.h))==0,'NVML')
    def sample(self):
        def get(f,*args,n=1,typ=dword):
            buf=(typ*n)()
            if getattr(self.lib,'nvmlDeviceGet'+f)(self.h,*args,c.byref(buf))==0:return buf[:]
            return [None]*n
        total,free,used=get('MemoryInfo',n=3,typ=quad)
        gpu,mc=get('UtilizationRates',n=2)
        flags=get('CurrentClocksThrottleReasons',typ=quad)[0]
        return dict(gpu_pct=gpu,controlador_mem_pct=mc,vram_MiB=used/M if used else None,
                    libre_vram_MiB=free/M if free else None,gpu_C=get('Temperature',0)[0],
                    gpu_MHz=get('ClockInfo',0)[0],gddr_MHz=get('ClockInfo',2)[0],
                    gpu_mW=get('PowerUsage')[0],limites_nvml=flags)
    def close(self):self.lib.nvmlShutdown()

class Item(c.Structure):
    _fields_=[('name',string),('value',v.PdhValue)]
array_api=api(v.D,'PdhGetFormattedCounterArrayW',sint,ptr,dword,ptr,ptr,ptr)
class PDH:
    def __init__(self,pid):
        self.pid=pid
        self.q=ptr()
        self.fields={}
        self.arrays={}
        require(v.query(None,0,c.byref(self.q))==0,'PDH')
        names={'cpu_pct':r'Processor(_Total)\% Processor Time','MHz_base':r'Processor Information(_Total)\Processor Frequency',
               'rend_cpu_pct':r'Processor Information(_Total)\% Processor Performance',
               'pag_entrada_s':r'Memory\Pages Input/sec','pag_salida_s':r'Memory\Pages Output/sec',
               'disco_lectura_Bs':r'PhysicalDisk(_Total)\Disk Read Bytes/sec','disco_escritura_Bs':r'PhysicalDisk(_Total)\Disk Write Bytes/sec',
               'disco_cola':r'PhysicalDisk(_Total)\Avg. Disk Queue Length','disco_s_op':r'PhysicalDisk(_Total)\Avg. Disk sec/Transfer',
               'disco_inactivo_pct':r'PhysicalDisk(_Total)\% Idle Time',
               'procesos':r'Process(*)\% Processor Time','priv':r'Process(*)\Working Set - Private',
               'ded':r'GPU Process Memory(*)\Dedicated Usage','shared':r'GPU Process Memory(*)\Shared Usage',
               'motor':r'GPU Engine(*)\Utilization Percentage'}
        for i in range(16):names[f'cpu_{i:02}']=rf'Processor({i})\% Processor Time'
        for name,path in names.items():
            handle=ptr()
            require(v.counter(self.q,'\\'+path,0,c.byref(handle))==0,name)
            (self.arrays if '*' in path else self.fields)[name]=handle
        self.read()
    def read(self):require(v.collect(self.q)==0,'Muestra PDH')
    def values(self,key):
        size,n=dword(),dword()
        h=self.arrays[key]
        array_api(h,512|0x8000,c.byref(size),c.byref(n),None)
        if not size.value:return {}
        buf=c.create_string_buffer(size.value+4096)
        size.value=len(buf)
        if array_api(h,512|0x8000,c.byref(size),c.byref(n),buf):return {}
        return {i.name.lower():i.value.number for i in (Item*n.value).from_buffer(buf) if i.value.status<2}
    def sample(self):
        self.read()
        data={}
        for name,h in self.fields.items():
            x=v.PdhValue()
            data[name]=x.number if v.value(h,512,None,c.byref(x))==0 and x.status<2 else None
        apps={}
        for key,label,scale in [('procesos','cpu_pct',16),('priv','privada_MiB',M)]:
            for raw,val in self.values(key).items():
                app=raw.split('#')[0]
                if app in ['idle','_total','']:continue
                item=apps.setdefault(app,dict(cpu_pct=0.,privada_MiB=0.))
                item[label]+=val/scale
        for app,k in [('spider-man2','juego'),('pulso','pulso'),('presentmon-2.6.1-x64','pm'),('python','python')]:
            vals=apps.pop(app,{})
            for key in ['cpu_pct','privada_MiB']:data[k+'_'+key]=vals.get(key)
        prefix='pid_'+str(self.pid)+'_'
        for k in ['ded','shared','motor']:
            arr=self.values(k)
            sub={name:val for name,val in arr.items() if name.startswith(prefix)}
            if k=='motor':
                data['motor_3d_pct']=max((val for name,val in sub.items() if 'engtype_3d' in name),default=None)
            else:data['juego_'+k+'_MiB']=sum(sub.values())/M if sub else None
        top=[]
        for key in ['cpu_pct','privada_MiB']:
            top+=sorted(apps,key=lambda a:-apps[a][key])[:6]
        return data,[dict(proceso=a,**apps[a]) for a in dict.fromkeys(top)]
    def close(self):v.close(self.q)

if __name__=='__main__':
    power()
    cards=adapters()
    print(cards)
    save(OUT/'dxgi.csv',cards)
    gpu=Nv()
    p=PDH(int(sys.argv[1]))
    time.sleep(1.2)
    print(gpu.sample())
    now=time.perf_counter()
    info,top=p.sample()
    print(info,top[:3],time.perf_counter()-now)
    print('Foco',v.pid(v.active()),'Hz',HZ)
    p.close()
    gpu.close()
