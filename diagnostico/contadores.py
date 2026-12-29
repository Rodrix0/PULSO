"""Proveedor Win32 externo. No abre el juego ni escribe políticas."""
import os,sys,ctypes as c,time
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'tests/fase3'))
from sensores import v,PDH,Nv,HZ,timer,M,power,api,ptr,sint,dword
OUT=ROOT/'mediciones/Fase3_2'
class Counters(PDH):
    def __init__(self,pid):
        self.pid=pid
        self.q=ptr()
        self.fields={}
        self.arrays={}
        self.cores=os.cpu_count() or 1
        v.require(v.query(None,0,c.byref(self.q))==0,'PDH')
        names={'cpu_pct':r'Processor(_Total)\% Processor Time','MHz_base':r'Processor Information(_Total)\Processor Frequency',
            'rend_cpu_pct':r'Processor Information(_Total)\% Processor Performance',
            'pag_entrada_s':r'Memory\Pages Input/sec','pag_salida_s':r'Memory\Pages Output/sec',
            'lecturas_pag_s':r'Memory\Page Reads/sec','commit_B':r'Memory\Committed Bytes',
            'limite_B':r'Memory\Commit Limit','compresion_B':r'Memory\Compressed Page Size',
            'disco_lectura_Bs':r'PhysicalDisk(_Total)\Disk Read Bytes/sec',
            'disco_escritura_Bs':r'PhysicalDisk(_Total)\Disk Write Bytes/sec',
            'disco_cola':r'PhysicalDisk(_Total)\Avg. Disk Queue Length','disco_s_op':r'PhysicalDisk(_Total)\Avg. Disk sec/Transfer',
            'disco_inactivo_pct':r'PhysicalDisk(_Total)\% Idle Time','pid':r'Process(*)\ID Process',
            'cpu':r'Process(*)\% Processor Time','res':r'Process(*)\Working Set - Private',
            'priv':r'Process(*)\Private Bytes','ws':r'Process(*)\Working Set',
            'ded':r'GPU Process Memory(*)\Dedicated Usage','shared':r'GPU Process Memory(*)\Shared Usage',
            'motor':r'GPU Engine(*)\Utilization Percentage'}
        if not pid:
            names={k:v for k,v in names.items() if '*' not in v}
        for i in range(self.cores):names[f'cpu_{i:02}']=rf'Processor({i})\% Processor Time'
        for name,path in names.items():
            h=ptr()
            if v.counter(self.q,'\\'+path,0,c.byref(h))==0:
                (self.arrays if '*' in path else self.fields)[name]=h
        try:
            self.gpu=Nv()
        except (OSError,AttributeError,RuntimeError):
            self.gpu=None
        self.read()
    def sample(self,pm=0,pulso=0):
        start=timer()
        self.read()
        data={}
        for name,h in self.fields.items():
            x=v.PdhValue()
            data[name]=x.number if v.value(h,512,None,c.byref(x))==0 and x.status<2 else None
        pct,free,_,total=v.memory()
        data.update(ram_pct=pct,usada_MiB=total-free,libre_MiB=free)
        if self.gpu:
            try:
                data.update(self.gpu.sample(),total_vram_MiB=None)
                if data['vram_MiB'] and data['libre_vram_MiB'] is not None:
                    data['total_vram_MiB']=data['vram_MiB']+data['libre_vram_MiB']
            except (OSError,AttributeError,RuntimeError):
                self.gpu.close()
                self.gpu=None
        sources={k:self.values(k) for k in self.arrays}
        roles={self.pid:'juego',os.getpid():'colector'}
        if pm:roles[pm]='pm'
        if pulso:roles[pulso]='pulso'
        apps=[]
        for name,num in sources.get('pid',{}).items():
            if not num or name=='_total':continue
            row=dict(pid=int(num),proceso=name.split('#')[0])
            for key,label,scale in [('cpu','cpu_pct',self.cores),('res','res_MiB',M),('priv','priv_MiB',M),('ws','ws_MiB',M)]:
                val=sources.get(key,{}).get(name)
                row[label]=val/scale if val is not None else None
            if row['proceso']=='memory compression':
                data['compresion_res_MiB']=row['res_MiB']
            if num in roles:
                data.update({roles[num]+'_'+k:row[k] for k in ('cpu_pct','ws_MiB','priv_MiB','res_MiB')})
            else:apps.append(row)
        top={}
        for k in ('cpu_pct','priv_MiB','res_MiB'):
            for r in sorted(apps,key=lambda r:-(r[k] or 0))[:6]:top[r['pid']]=r
        for k in ('ded','shared','motor'):
            sub={n:x for n,x in sources.get(k,{}).items() if n.startswith(f'pid_{self.pid}_')}
            if k=='motor':
                data['motor_3d_pct']=max((x for n,x in sub.items() if 'engtype_3d' in n),default=None)
            else:data['juego_'+k+'_MiB']=sum(sub.values())/M if sub else None
        data['medicion_ms']=(timer()-start)*1000/HZ
        return data,list(top.values())
    def close(self):
        super().close()
        if self.gpu:self.gpu.close()

if __name__=='__main__':
    p=Counters(int(sys.argv[1]))
    time.sleep(1)
    print(p.sample()[0])
    p.close()
