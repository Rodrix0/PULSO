"""Banco externo de coste. Inicia únicamente instancias propias y sin permisos."""
import csv,os,sys,time,subprocess,datetime,uuid,ctypes as c
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
sys.path.insert(0,str(ROOT/'diagnostico'))
from coste import info,motor,finish,v,power,api,sint,ptr
from serie import digest,EXE,SHA
out=ROOT/'mediciones/Fase3_3'
bin=ROOT/'gaming/target/release/pulso-gaming.exe'
handles=api(v.K,'GetProcessHandleCount',sint,ptr,ptr)
def start(folder,seconds,mode):
    folder.mkdir(exist_ok=True,parents=True)
    return subprocess.Popen([str(bin),mode,str(seconds)],env=dict(os.environ,LOCALAPPDATA=str(folder)),creationflags=subprocess.CREATE_NO_WINDOW)
def observe(folder,procs,seconds):
    with (folder/'coste.csv').open('x',newline='',encoding='utf8') as f:
        t=time.perf_counter()
        w=None
        for i in range(seconds//2+1):
            time.sleep(max(0,t+2*i-time.perf_counter()))
            power()
            for role,p in procs.items():
                if p.poll() is not None:
                    if role=='detector' and p.returncode==0:return
                    raise RuntimeError('Proceso interrumpido')
                n=c.c_uint()
                v.require(handles(int(p._handle),c.byref(n)),'Handles')
                row=dict(seg=time.perf_counter()-t,hora=datetime.datetime.now().isoformat(),rol=role,pid=p.pid,
                         handles=n.value,logicos=os.cpu_count(),**info(p))
                if not w:
                    w=csv.DictWriter(f,row.keys());w.writeheader()
                w.writerow(row)
            f.flush()
def run():
    power()
    folder=out/sys.argv[1]
    v.require(folder.parent==out and not folder.exists(),'Elegir una carpeta nueva')
    folder.mkdir(parents=True)
    if sys.argv[2]=='juegos':
        p=start(folder,1200,'prueba')
        print('Detector',p.pid,folder,flush=True)
        observe(folder,dict(detector=p),1200)
        v.require(p.wait(10)==0,'Detector')
    else:
        v.require(digest(EXE)==SHA,'RC inesperada')
        tmp=ROOT/'.tools/fase3'/uuid.uuid4().hex
        rc=motor('Simulacion',tmp)
        try:
            for name in ('antes','despues'):
                dest=folder/name
                dest.mkdir()
                procs=dict(rc=rc)
                if name=='despues':procs['detector']=start(dest,68,'observar')
                time.sleep(5)
                print('Inicio',name,flush=True)
                observe(dest,procs,60)
                if name=='despues':v.require(procs['detector'].wait(10)==0,'Detector')
        finally:finish(rc,tmp)
if __name__=='__main__':run()
