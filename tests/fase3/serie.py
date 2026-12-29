"""Serie observacional en corriente. Nunca abre, cierra ni controla el juego."""
from sensores import ROOT,OUT,PDH,Nv,v,power,require,save,settings,timer,HZ
from datetime import datetime
from pathlib import Path
import time, sys, os, hashlib, subprocess, csv, json, uuid

EXE=ROOT/'dist/PULSO-0.2.0-rc.1-win64/pulso.exe'
PM=ROOT/'.tools/fase3/PresentMon-2.6.1-x64.exe'
SHA='a57fd7e7b6338cb97764ebed97db0bd3a926875933ac996fdb6327786d143471'
PM_SHA='809c339627136cb618b1c702a330045614d90bed42a9a4c74f0d817d8142845a'
ORDER=['Windows','Simulacion','Rendimiento','Simulacion','Rendimiento','Windows','Rendimiento','Windows','Simulacion']
DURATION=60
WARMUP=60
SETTLE=10

def stamp():
    return datetime.now().astimezone().isoformat(timespec='milliseconds')
def say(*args):
    print(stamp(),*args,flush=True)
def digest(p):
    return hashlib.sha256(p.read_bytes()).hexdigest()
def motor(name,base):
    require(not v.find('PulsoDesktopPhase1','PULSO'),'Otra instancia en ejecución')
    if name=='Windows':return None
    folder=base/'PULSO-Alpha'
    folder.mkdir(parents=True)
    profile='Rendimiento' if name=='Rendimiento' else 'Equilibrado'
    (folder/'perfil.txt').write_text(profile,encoding='utf8')
    proc=subprocess.Popen([str(EXE),'--tray'],env=dict(os.environ,LOCALAPPDATA=str(base)))
    try:
        for _ in range(80):
            time.sleep(.1)
            h=v.window(proc)
            if h and v.get_item(h,23) and v.message(v.get_item(h,40),395)>0:break
        require(h and not v.visible(h) and not (folder/'permitidas.txt').exists(),'Bandeja')
        require(v.caption(v.get_item(h,23)).startswith('Activar modo real'),'Modo inicial')
        if name=='Rendimiento':v.mode(proc,profile)
        return proc
    except BaseException:
        v.exit_app(proc)
        raise
def finish(proc,base):
    v.exit_app(proc)
    f=base/'PULSO-Alpha'
    for filename in ('pendientes.txt','eco-pendientes.txt','permitidas.txt'):
        p=f/filename
        require(not p.exists() or not p.stat().st_size,'Diario o permiso inesperado')
    log=f/'acciones.log'
    if log.exists():
        s=log.read_text(encoding='utf8')
        require(not any(k in s for k in ['Aplicada','aplicaría','Error']), 'Revisar diario')
def check(pid,proc):
    power()
    require(v.pid(v.active())==pid,'Foco ajeno al juego')
    if proc:require(proc.poll() is None and v.window(proc),'PULSO ausente')
    else:require(not v.find('PulsoDesktopPhase1','PULSO'),'PULSO inesperado')
def paused_until(t):
    time.sleep(max(0,(t-timer())/HZ))

def main(pid,destination,first=1):
    require(first in (1,2,3),'Ronda')
    folder=OUT/destination
    require(folder.parent==OUT and folder.is_dir() and not (folder/'bloques.csv').exists(),'Carpeta de captura')
    raw=folder/'cuadros.csv'
    require(digest(EXE)==SHA and digest(PM)==PM_SHA,'Ejecutables')
    base=ROOT/'.tools/fase3'/uuid.uuid4().hex
    power()
    cfg=settings()
    meta=dict(inicio=stamp(),pid=pid,sha256=SHA,presentmon=PM_SHA,hz=HZ,segundos=DURATION,
              preparacion=WARMUP,estabilizacion=SETTLE,orden=ORDER,desde_ronda=first,graphics=cfg)
    def write():
        (folder/'serie.json').write_text(json.dumps(meta,indent=2),encoding='utf8')
    write()
    for _ in range(75):
        if v.pid(v.active())==pid and raw.exists() and raw.stat().st_size>2048:break
        time.sleep(1)
    require(raw.exists() and raw.stat().st_size>2048,'Sin captura del juego')
    # PresentMon bloquea el CSV hasta completar la traza. Validar el reloj al analizar.
    gpu=Nv()
    pdh=PDH(pid)
    summary=[]
    samples=[]
    others=[]
    try:
        say('Calentamiento',WARMUP)
        for _ in range(WARMUP):
            power()
            time.sleep(1)
        for idx,name in enumerate(ORDER,1):
            if idx<=3*(first-1):continue
            temp=base/str(idx)
            proc=motor(name,temp)
            try:
                say('Preparación',idx,name,'foco',v.pid(v.active()))
                stable=0
                for _ in range(55):
                    time.sleep(1)
                    stable=stable+1 if v.pid(v.active())==pid else 0
                    if stable>=SETTLE:break
                check(pid,proc)
                require(stable>=SETTLE and cfg==settings(),'Configuración o escena inestable')
                pdh.read()
                epoch=timer()
                wall=stamp()
                t0=v.proc_cpu(proc)
                start_size=raw.stat().st_size
                tick=v.input_tick()
                changed=0
                say('Bloque',idx,name)
                rows=[];background=[]
                for i in range(1,DURATION+1):
                    paused_until(epoch+i*HZ)
                    q=timer()
                    require(q-epoch-i*HZ<HZ*.5,'Atraso de muestreo')
                    check(pid,proc)
                    pct,free,commit,total=v.memory()
                    nv=gpu.sample()
                    metrics,top=pdh.sample()
                    now=v.input_tick()
                    tag=dict(bloque=idx,modo=name,seg=i,qpc=q)
                    rows.append(dict(**tag,ram_pct=pct,usada_MiB=total-free,libre_MiB=free,
                        compromiso_libre_MiB=commit,entrada=int(now!=tick),**nv,**metrics,medicion_ms=(timer()-q)*1000/HZ))
                    changed+=int(now!=tick)
                    tick=now
                    background.extend(dict(**tag,**app) for app in top)
                own=v.proc_cpu(proc)-t0
                require(raw.stat().st_size>start_size,'Captura ETW interrumpida')
                require(cfg==settings(),'Cambios gráficos')
            finally:
                finish(proc,temp)
            samples+=rows
            others+=background
            summary.append(dict(bloque=idx,ronda=(idx-1)//3+1,modo=name,inicio=wall,desde=epoch,hasta=epoch+DURATION*HZ,
                seg=DURATION,entrada_s=changed,cpu_s_pulso=own,prioridades_modificadas=0))
            save(folder/'muestras.csv',samples)
            save(folder/'secundarios.csv',others)
            save(folder/'bloques.csv',summary)
            say('Completo',idx,name,'entrada',changed,'VRAM',round(rows[-1]['vram_MiB']),'GPU',rows[-1]['gpu_C'])
        meta.update(fin=stamp())
        write()
    finally:
        pdh.close()
        gpu.close()
if __name__=='__main__':
    main(int(sys.argv[1]),sys.argv[2],int(sys.argv[3]) if len(sys.argv)>3 else 1)
