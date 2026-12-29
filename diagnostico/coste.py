"""Consumo de la RC en bandeja y del analizador como proceso separado."""
from sesion import OUT,ROOT,motor,finish,power,v,api,sint,ptr,save
from procesar import BIN,read
import ctypes as c,os,subprocess,time,sys,uuid,datetime

class Mem(c.Structure):
    _fields_=[('cb',c.c_uint),('faults',c.c_uint)]+[(k,c.c_size_t) for k in 'peak current a b d e pf pfpeak private'.split()]
get=api(v.K,'K32GetProcessMemoryInfo',sint,ptr,ptr,c.c_uint)
def info(proc):
    m=Mem()
    m.cb=c.sizeof(m)
    if not get(int(proc._handle),c.byref(m),m.cb):raise c.WinError(c.get_last_error())
    return dict(cpu_s=v.proc_cpu(proc),ws_MB=m.current/1e6,peak_MB=m.peak/1e6,privada_MB=m.private/1e6)
def idle(label):
    power()
    temp=ROOT/'.tools/fase3'/uuid.uuid4().hex
    proc=motor('Simulacion',temp)
    try:
        time.sleep(5)
        rows=[]
        start=time.perf_counter()
        for i in range(31):
            time.sleep(max(0,start+2*i-time.perf_counter()))
            power()
            v.require(v.window(proc) and not v.visible(v.window(proc)),'Bandeja')
            rows.append(dict(hora=datetime.datetime.now().isoformat(),seg=time.perf_counter()-start,**info(proc)))
        save(OUT/f'reposo_{label}.csv',rows)
        print('CPU %',100*(rows[-1]['cpu_s']-rows[0]['cpu_s'])/(rows[-1]['seg']-rows[0]['seg'])/os.cpu_count(),
              'RAM MB',sum(r['ws_MB'] for r in rows)/len(rows),'max',max(r['ws_MB'] for r in rows))
    finally:finish(proc,temp)
def bench():
    rows=[]
    src=ROOT/'mediciones/Fase3_1/visibles.csv'
    for idx in range(1,10):
        data=''.join(f"{r['t_s']},{r['ms']}\n" for r in read(src) if int(r['bloque'])==idx)
        t=time.perf_counter()
        p=subprocess.Popen([str(BIN),'60','2','0','-'],stdin=subprocess.PIPE,stdout=subprocess.PIPE,text=True)
        stdout,_=p.communicate(data,timeout=20)
        elapsed=time.perf_counter()-t
        v.require(p.returncode==0,'Error de análisis')
        rows.append(dict(bloque=idx,cuadros=data.count('\n'),transcurrido_ms=elapsed*1000,**info(p)))
    save(OUT/'coste_rust.csv',rows)
    print(rows[0])
if __name__=='__main__':
    if sys.argv[1]=='rust':bench()
    else:idle(sys.argv[1])
