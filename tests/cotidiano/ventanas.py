"""Win32. Medición de la sesión e interacción limitada a las instancias propias."""
import ctypes as c
from ctypes import wintypes as w
from time import sleep, monotonic
import subprocess, uuid
from pathlib import Path

K,U,P,D = (c.WinDLL(lib, use_last_error=True) for lib in ("kernel32","user32","powrprof","pdh"))
ptr, dword, quad, sint, string = c.c_void_p,c.c_uint32,c.c_uint64,c.c_int32,c.c_wchar_p

def api(dll,name,out,*args):
    f=getattr(dll,name)
    f.restype=out
    f.argtypes=args
    return f

class Energy(c.Structure):
    _fields_=[("ac",c.c_ubyte),("flags",c.c_ubyte),("pct",c.c_ubyte),("saver",c.c_ubyte),("life",quad)]
class Battery(c.Structure):
    _fields_=[("ac",c.c_ubyte),("present",c.c_ubyte),("charging",c.c_ubyte),("discharging",c.c_ubyte),("pad",dword),("full",dword),("remaining",dword),("rate",sint),("rest",dword*3)]
class Mem(c.Structure):
    _fields_=[("size",dword),("load",dword),("total",quad),("avail",quad),("commit",quad),("free",quad),("rest",quad*3)]
class PdhValue(c.Structure):
    _fields_=[("status",dword),("number",c.c_double)]

sys_power=api(K,"GetSystemPowerStatus",sint,ptr)
battery_info=api(P,"CallNtPowerInformation",sint,sint,ptr,dword,ptr,dword)
global_memory=api(K,"GlobalMemoryStatusEx",sint,ptr)
times=api(K,"GetSystemTimes",sint,ptr,ptr,ptr)
process_times=api(K,"GetProcessTimes",sint,ptr,ptr,ptr,ptr,ptr)
process_info=api(K,"GetProcessInformation",sint,ptr,sint,ptr,dword)
active=api(U,"GetForegroundWindow",ptr)
owner=api(U,"GetWindowThreadProcessId",dword,ptr,ptr)
find=api(U,"FindWindowW",ptr,string,string)
next_child=api(U,"FindWindowExW",ptr,ptr,ptr,string,string)
get_item=api(U,"GetDlgItem",ptr,ptr,sint)
visible=api(U,"IsWindowVisible",sint,ptr)
post=api(U,"PostMessageW",sint,ptr,dword,quad,quad)
send=api(U,"SendMessageTimeoutW",quad,ptr,dword,quad,ptr,dword,dword,ptr)
foreground=api(U,"SetForegroundWindow",sint,ptr)
awaken=api(K,"SetThreadExecutionState",dword,dword)
query=api(D,"PdhOpenQueryW",dword,string,quad,ptr)
counter=api(D,"PdhAddEnglishCounterW",dword,ptr,string,quad,ptr)
collect=api(D,"PdhCollectQueryData",dword,ptr)
value=api(D,"PdhGetFormattedCounterValue",dword,ptr,dword,ptr,ptr)
close=api(D,"PdhCloseQuery",dword,ptr)
get_input=api(U,"GetLastInputInfo",sint,ptr)
get_plan=api(P,"PowerGetActiveScheme",dword,ptr,ptr)
free=api(K,"LocalFree",ptr,ptr)
MIB=2**20

def require(ok,msg):
    if not ok: raise RuntimeError(msg)
def pid(h):
    n=dword()
    if h: owner(h,c.byref(n))
    return n.value
def input_tick():
    v=(dword*2)(8,0)
    require(get_input(v),"Última entrada")
    return v[1]
def memory():
    m=Mem()
    m.size=c.sizeof(m)
    require(global_memory(c.byref(m)),"Memoria")
    return (100*(1-m.avail/m.total),m.avail/MIB,m.free/MIB,m.total/MIB)
def energy():
    p,b=Energy(),Battery()
    require(sys_power(c.byref(p)),"Sin alimentación identificable")
    valid=battery_info(5,None,0,c.byref(b),c.sizeof(b))==0 and b.present
    watts=None
    if valid and p.ac==0 and not b.ac and b.discharging and not b.charging and -2147483648<b.rate<-1:
        watts=-b.rate/1000
    return p.ac,p.pct,p.saver,watts,b.remaining if valid else None
def plan():
    v=ptr()
    require(get_plan(None,c.byref(v))==0,"Plan inaccesible")
    try: return str(uuid.UUID(bytes_le=c.string_at(v,16)))
    finally: free(v)
def brightness():
    r=subprocess.run(["powershell.exe","-NoLogo","-NoProfile","-NonInteractive","-Command",
        "(Get-CimInstance -Namespace root/wmi -ClassName WmiMonitorBrightness | Select-Object -First 1).CurrentBrightness"],
        capture_output=True,timeout=12,creationflags=subprocess.CREATE_NO_WINDOW)
    s=r.stdout.strip()
    return int(s) if s.isdigit() else None
def cpu():
    i,k,u=quad(),quad(),quad()
    require(times(c.byref(i),c.byref(k),c.byref(u)),"CPU")
    return i.value,k.value+u.value
def proc_cpu(proc):
    if not proc:return 0
    a,b,k,u=quad(),quad(),quad(),quad()
    require(process_times(int(proc._handle),c.byref(a),c.byref(b),c.byref(k),c.byref(u)),"Tiempo del proceso")
    return (k.value+u.value)*1.e-7
def policy(proc):
    if not proc:return None,None
    ram=dword()
    power=(dword*3)(1,0,0)
    for info,data in [(0,ram),(4,power)]:
        require(process_info(int(proc._handle),info,c.byref(data),c.sizeof(data)),"Estado efectivo de política")
    return ram.value,tuple(power)[1:]
class Pages:
    def __init__(self):
        self.q=ptr()
        require(query(None,0,c.byref(self.q))==0,"Abrir PDH")
        self.ct=[]
        for field in ["Pages Input/sec","Pages Output/sec","Page Reads/sec"]:
            h=ptr()
            require(counter(self.q,"\\Memory\\"+field,0,c.byref(h))==0,field)
            self.ct.append(h)
        require(collect(self.q)==0,"PDH inicial")
    def read(self):
        require(collect(self.q)==0,"PDH")
        out=[]
        for h in self.ct:
            v=PdhValue()
            require(value(h,512,None,c.byref(v))==0 and v.status<2,"PDH sin valor válido")
            out.append(v.number)
        return out
    def finish(self):close(self.q)
def message(h,m,arg=0,data=None):
    v=quad()
    require(h and send(h,m,arg,data,2,3000,c.byref(v)),"Ventana sin respuesta")
    return v.value
def caption(h):
    b=c.create_unicode_buffer(600)
    message(h,13,len(b),b)
    return b.value
def window(proc):
    h=find("PulsoDesktopPhase1","PULSO")
    return h if proc and pid(h)==proc.pid else None
def mode(proc,name):
    h=window(proc)
    require(h and not visible(h) and caption(get_item(h,23)).startswith("Activar modo real"),"No comenzó en simulación")
    require(post(h,273,23,0),"Solicitar modo real")
    for _ in range(60):
        sleep(.08)
        dlg=find("#32770","PULSO")
        if pid(dlg)!=proc.pid:continue
        item=None
        while (item:=next_child(dlg,item,"Static",None)):
            if ("Activar el modo real con el perfil "+name+"?") in caption(item):
                message(get_item(dlg,6),245)
                sleep(.25)
                require(caption(get_item(h,23)).startswith("Volver a simulaci"),"Modo real no confirmado")
                return
    raise RuntimeError("No apareció la confirmación de la instancia aislada")
def exit_app(proc):
    if not proc or proc.poll() is not None:return
    d=find("#32770","PULSO")
    if pid(d)==proc.pid:
        post(d,273,7,0)
        sleep(.3)
    h=window(proc)
    require(h and post(h,273,24,0),"No se pudo salir de la instancia de prueba")
    require(proc.wait(12)==0,"Salida no limpia")
