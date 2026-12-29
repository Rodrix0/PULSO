"""Control instrumental sin ETW, sin PULSO ni interacción con ventanas."""
import sys
from sesion import timer,HZ,wait,stamp,v,power,Counters,OUT,flush
def probe(pid, seconds=30):
    if not 1<=seconds<=120 or pid<=0: raise ValueError('Parámetros')
    power()
    folder=OUT/('control-'+stamp().split('.')[0].replace(':',''))
    folder.mkdir(parents=True)
    p=Counters(pid)
    rows=[];apps=[]
    try:
        start=timer()
        for j in range(1,seconds+1):
            wait(start+j*HZ)
            power()
            tag=dict(seg=j,hora=stamp(),qpc=timer())
            data,other=p.sample()
            rows.append(dict(**tag,juego_pid=pid,foco=int(v.pid(v.active())==pid),**data))
            apps.extend(dict(**tag,**r) for r in other)
    finally:
        p.close()
        flush(folder/'muestras.csv',rows)
        flush(folder/'secundarios.csv',apps)
    print(folder,len(rows))
if __name__=='__main__':probe(int(sys.argv[1]))
