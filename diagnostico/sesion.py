"""Marcadores QPC. Nunca se envía un evento al juego."""
import sys,time,uuid,json,os,winsound,csv,datetime,ctypes as c
from contadores import ROOT,OUT,Counters,HZ,timer,power,v,api,ptr,sint
sys.path.insert(0,str(ROOT/'tests/fase3'))
from serie import motor,finish,EXE,digest,SHA,ORDER
from sensores import save
def stamp():return datetime.datetime.now().astimezone().isoformat(timespec='milliseconds')
def wait(deadline):time.sleep(max(0,(deadline-timer())/HZ))
def display():
    h=api(v.U,'GetDC',ptr,ptr)(None)
    try:
        caps=api(c.WinDLL('gdi32'),'GetDeviceCaps',sint,ptr,sint)
        return [caps(h,index) for index in [118,117,116]]
    finally:api(v.U,'ReleaseDC',sint,ptr,ptr)(None,h)
def signal(freq,ms,mute):
    if not mute:
        try:winsound.Beep(freq,ms)
        except RuntimeError:print('Sin señal de sonido',flush=True)
def flush(path,rows):
    if not rows:return
    # El esquema de contadores cambia cuando un proveedor no está disponible.
    fields=list(dict.fromkeys(k for r in rows for k in r))
    with path.open('w',encoding='utf-8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=fields)
        w.writeheader()
        w.writerows(rows)
def run(pid,code,pm,seconds,rest,rounds,first,modes,prep,mute,system,continuous=0):
    root=OUT/code
    v.require(root.parent==OUT and not (root/'sesion.json').exists(),'Carpeta')
    v.require(digest(EXE)==SHA,'RC diferente')
    power()
    freq=display()
    order=[(i+1,n) for i,n in enumerate(ORDER) if first<=(i//3+1)<=rounds and i%3<modes]
    meta=dict(pid=pid,hz=HZ,rc=SHA,inicio=stamp(),escenario=code.rsplit('-',2)[0],
              reloj='QPC',pantalla=freq,seg=seconds,pausa=rest,preparacion=prep,
              pid_pm=pm,solo_equipo=system,orden=order,continuo=continuous,plan=v.plan())
    def write(): (root/'sesion.json').write_text(json.dumps(meta,indent=2),encoding='utf8')
    write()
    print(stamp(),'Preparación',prep,'s',freq,flush=True)
    p=Counters(0 if system else pid)
    blocks=[];samples=[];processes=[]
    try:
        time.sleep(prep)
        for idx,name in order:
            power()
            temp=ROOT/'.tools/fase3'/uuid.uuid4().hex
            proc=motor(name,temp)
            try:
                print(stamp(),'Preparando',idx,name,'foco',v.pid(v.active())==pid,flush=True)
                deadline=timer()+rest*HZ
                sound=not continuous or idx==order[0][0]
                if sound:
                    for s in (3,2,1):
                        wait(deadline-s*HZ)
                        signal(600,85,mute)
                wait(deadline)
                power()
                if sound:signal(1250,240,mute)
                p.read()
                start=timer()
                h=stamp()
                print(h,'Inicio',idx,name,flush=True)
                rows=[];apps=[]
                for j in range(1,seconds+1):
                    wait(start+j*HZ)
                    now=timer()
                    power()
                    focus=int(v.pid(v.active())==pid)
                    v.require((proc and proc.poll() is None and v.window(proc)) or
                              (not proc and not v.find('PulsoDesktopPhase1','PULSO')),'Instancia')
                    m,extra=p.sample(pm,proc.pid if proc else 0)
                    tag=dict(bloque=idx,modo=name,seg=j,qpc=now)
                    rows.append(dict(**tag,foco=focus,**m))
                    apps.extend(dict(**tag,**r) for r in extra)
                if not continuous or idx==order[-1][0]:signal(370,500,mute)
                lost=sum(not r['foco'] for r in rows)
                late=max(abs((r['qpc']-start)/HZ-r['seg']) for r in rows)
                stable=display()==freq and v.plan()==meta['plan']
                b=dict(bloque=idx,ronda=(idx-1)//3+1,modo=name,inicio=h,desde=start,
                       hasta=start+seconds*HZ,seg=seconds,sin_foco=lost,demora_s=late,
                       valido=int(lost==0 and late<.5 and stable))
            finally:
                finish(proc,temp)
            blocks.append(b);samples.extend(rows);processes.extend(apps)
            save(root/'bloques.csv',blocks)
            flush(root/'muestras.csv',samples)
            flush(root/'secundarios.csv',processes)
            print(stamp(),'Fin',idx,name,'sin foco',lost,'válido',b['valido'],flush=True)
            if lost>=seconds//2:break
        signal(370,500,mute)
        meta.update(fin=stamp())
        write()
    finally:p.close()
if __name__=='__main__':run(int(sys.argv[1]),sys.argv[2],*map(int,sys.argv[3:]))
