"""Matriz local de PULSO. Usa el ejecutable release publicado en el directorio de trabajo."""
import argparse, csv, hashlib, json, mmap, os, secrets, shutil, statistics, struct, subprocess
from datetime import datetime
from pathlib import Path
from time import monotonic,sleep
import ventanas as win
from ventanas import require, MIB
from navegacion import BASE, ROOT, TOOLS, Browser, environment

PROFILES=['Windows','Simulacion','Equilibrado','Ahorro','Rendimiento','Personalizado']
# En las tres rondas cada condición pasa por el par inicial, central y final.
ORDER=[[0,1,2,3,4,5],[5,4,1,0,3,2],[3,2,5,4,0,1]]
EXE=ROOT/'target/release/pulso.exe'
# El ensayo anterior distribuía su reserva entre coordinador y auxiliar.
MAX_BLOCKS=(5632+384)//32
def digest(file):
    with file.open('rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()

class Geometry:
    def __init__(self,folder):
        self.path=TOOLS/'blender-5.2/blender.exe'
        origin=Path(os.environ['ProgramFiles'])/'Blender Foundation/Blender 5.2/blender.exe'
        if not self.path.is_file():
            shutil.copytree(origin.parent,self.path.parent)
        require(digest(self.path)==digest(origin),'Copia de Blender distinta')
        self.folder=folder
        self.proc=None
        self.tag='Local\\Pulso'+secrets.token_hex(20)
        self.map=mmap.mmap(-1,64,tagname=self.tag)
    def start(self):
        env=environment(self.folder/'blender')
        env.update(PULSO_BANCO=self.tag,BLENDER_USER_RESOURCES=str(self.folder/'config'))
        with (self.folder/'blender.log').open('w') as log:
            self.proc=subprocess.Popen([str(self.path),'--factory-startup','--offline-mode','--disable-autoexec','-noaudio',
                '-t','2','-p','0','0','740','480','--python-exit-code','15','-P',str(BASE/'geometria.py')],
                env=env,cwd=self.folder,stdout=log,stderr=log)
        for _ in range(450):
            require(self.proc.poll() is None,'Blender terminó durante el inicio')
            if self.map[1]:break
            sleep(.1)
        require(self.map[1],'No respondió la copia de Blender')
        self.original=win.policy(self.proc)
        print('Políticas al iniciar Blender',self.original)
    def work(self):
        if not self.proc:return 0
        require(self.proc.poll() is None,"Blender se cerró")
        return struct.unpack_from('Q',self.map,8)[0]
    def close(self):
        self.map[0]=2
        if self.proc:
            code=self.proc.wait(18)
            print('Salida del auxiliar de geometría',code)
        self.map.close()

def start_pulso(profile,path,folder):
    require(not win.find('PulsoDesktopPhase1','PULSO'),'PULSO ya está abierto')
    if profile=='Windows':return None
    folder.mkdir(parents=True)
    conf=folder/'PULSO-Alpha'
    conf.mkdir()
    value='Equilibrado' if profile=='Simulacion' else profile
    (conf/'perfil.txt').write_text(value,encoding='utf8')
    if path:
        rule='personal\tProteger\t' if profile=='Personalizado' else ''
        (conf/'permitidas.txt').write_text(rule+'eco\t'+str(path),encoding='utf8')
    env=dict(os.environ,LOCALAPPDATA=str(folder))
    p=subprocess.Popen([str(EXE),'--tray'],env=env)
    try:
        for _ in range(80):
            sleep(.1)
            h=win.window(p)
            if h and win.get_item(h,23):break
        require(h and not win.visible(h),'Bandeja inaccesible')
        require(win.caption(win.get_item(h,23)).startswith('Activar modo real'),'Inicio sin simulación')
        if profile!='Simulacion':win.mode(p,profile)
        return p
    except BaseException:
        win.exit_app(p)
        raise

def inspect_log(folder):
    conf=folder/'PULSO-Alpha'
    file=conf/'acciones.log'
    data=file.read_text(encoding='utf8') if file.exists() else ''
    for name in ['pendientes.txt','eco-pendientes.txt']:
        f=conf/name
        require(not f.exists() or not f.stat().st_size,'Diario no vacío')
    require('Error' not in data,'Fallo del motor')
    return {'previstas':data.count('aplicaría'),'aplicadas':data.count('· Aplicada ·'),
            'restauradas':data.count('· Revisión y restauración ·'),'sim_restauradas':data.count('restauraría')}

def save(file,rows):
    if not rows: return
    with file.open('w',encoding='utf8',newline='') as f:
        out=csv.DictWriter(f,fieldnames=rows[0].keys())
        out.writeheader()
        out.writerows(rows)

def wait_to(t):
    sleep(max(0,t-monotonic()))

def check_ram(status,pag):
    pct,free,commit,total=status
    require(pct<89.5 and free>1700 and commit>4096,'Margen de RAM insuficiente')
    require(pag<4096,f'Se interrumpe por actividad de paginación · {pag:.0f}/s, RAM {pct:.2f}%')
def allocate(blocks):
    pct,free,commit,total=win.memory()
    require(free>1764 and commit>4200 and len(blocks)<MAX_BLOCKS,f'Límite de reserva · {free:.0f} MiB disponibles, {pct:.2f} % ocupado')
    # Escribir en cada página sin usar APIs de limpieza ni fijar páginas.
    v=bytearray(32*MIB)
    for j in range(8192):struct.pack_into('Q',v,j*4096,len(blocks)*8192+j)
    blocks.append(v)

def grow(blocks,pages,browser):
    # Separar las lecturas de archivos de la apertura de las aplicaciones.
    print('Páginas/s durante el arranque',round(pages.read()[0]),flush=True)
    quiet=0
    for _ in range(30):
        sleep(1)
        browser.check()
        quiet=quiet+1 if pages.read()[0]<512 else 0
        if quiet>=4:break
    require(quiet>=4,'Sin margen de E/S antes de la rampa')
    start=last=monotonic()
    p=0
    while True:
        browser.check()
        require(win.energy()[0]==1 and monotonic()-start<48,'Cambio de corriente o demora')
        if monotonic()-last>=1:
            p=pages.read()[0]
            last=monotonic()
        status=win.memory()
        check_ram(status,p)
        if status[0]>=88.23 or len(blocks)==MAX_BLOCKS:
            print(f'Ocupación tras rampa {status[0]:.2f} %',flush=True)
            return
        allocate(blocks)
        sleep(.14)

def take(case,browser,geom,pages,tmp,scene,seconds,idx):
    ram=scene=='ram'
    ac=0 if scene=='bateria' else 1
    flags=win.energy()
    require(flags[0]==ac and (ac or 20<flags[1]<=100),'Se necesita la fuente prevista y reserva de batería')
    brightness=win.brightness()
    plan=win.plan()
    reference=win.input_tick()
    browser.text=f'Bloque {idx} · Lectura y reproducción local'
    mem=win.memory()
    require(mem[0]<78 and mem[1]>3072 and mem[2]>6144,'Equipo sin margen de memoria')
    proc=None
    worker=geom.proc if geom else None
    samples=[]
    allocations=[]
    maxram=0
    recovery=None
    try:
        proc=start_pulso(case,geom.path if geom else None,tmp)
        browser.start()
        t=browser.go('warmup',6)
        while browser.done is None and monotonic()-t<12:sleep(.1)
        require(browser.done,'Falló el precalentamiento')
        browser.top()
        if geom:geom.map[0]=1
        sleep(2)
        if ram:
            grow(allocations,pages,browser)
            maxram=len(allocations)*32
        browser.check()
        print(f'{datetime.now():%H:%M:%S} · bloque {idx} {case} · {flags[1]} % · brillo {brightness} · {maxram} MiB',flush=True)
        t0=browser.go(idx,seconds)
        cpu0=win.cpu()
        own0=win.proc_cpu(proc)
        bg0=win.proc_cpu(worker)
        jobs0=geom.work() if geom else 0
        pages.read()
        for i in range(seconds+1):
            if ram:
                while monotonic()+.15<t0+i:
                    sleep(.14)
                    browser.check()
                    check_ram(win.memory(),0)
                    require(win.energy()[0]==1,'Cambio de corriente')
            wait_to(t0+i)
            browser.check()
            m=win.memory()
            acnow,level,saver,watts,capacity=win.energy()
            require(acnow==ac and (ac or 20<level<=100),'Cambio de alimentación o reserva')
            if proc:require(proc.poll() is None and win.window(proc),'Instancia ausente')
            reads,writes,ops=pages.read() if i else (0,0,0)
            if ram:
                check_ram(m,reads)
                if m[0]<88.13 and len(allocations)<MAX_BLOCKS and i<seconds:
                    allocate(allocations)
                    maxram=len(allocations)*32
            else:require(m[0]<80,'Presión no prevista')
            prior,eco=win.policy(worker)
            if geom and case in ('Windows','Simulacion','Personalizado','Rendimiento'):
                require((prior,eco)==geom.original,'Se modificó una política excluida')
            count=geom.work() if geom else 0
            cpu1=win.cpu()
            cpu=100*(1-(cpu1[0]-cpu0[0])/(cpu1[1]-cpu0[1])) if i and cpu1[1]>cpu0[1] else None
            cpu0=cpu1
            samples.append(dict(bloque=idx,modo=case,seg=monotonic()-t0,ac=acnow,bateria=level,ahorro=saver,
              W=watts,mWh=capacity,cpu=cpu,ram_pct=m[0],libre_MiB=m[1],usada_MiB=m[3]-m[1],entrada_s=reads,salida_s=writes,
              lecturas_s=ops,prioridad=prior,eco=str(eco),mallas=count-jobs0,entrada_usuario=int(win.input_tick()!=reference)))
        total=monotonic()-t0
        duration_bg=win.proc_cpu(worker)-bg0
        duration_app=win.proc_cpu(proc)-own0
        released=monotonic()
        allocations.clear()
        while not browser.done and monotonic()-t0<seconds+5:sleep(.02)
        web=browser.done
        require(web and web['id']==idx and not web['lost'] and web['before']['playing'] and web['after']['playing'],'Medición web interrumpida')
        require(len(web['rows'])==seconds*4 and all(r[3]==75 for r in web['rows']),'Trabajo web incompleto')
        if geom:geom.map[0]=0
        if ram:
            for i in range(23):
                wait_to(released+i)
                browser.check()
                if geom and win.policy(worker)==geom.original and recovery is None:recovery=monotonic()-released
            require(win.memory()[0]<80 and (not geom or win.policy(worker)==geom.original),'No se recuperó la presión')
        require(win.plan()==plan and win.brightness()==brightness,'Plan o brillo modificado')
    finally:
        allocations.clear()
        if geom:geom.map[0]=0
        try:win.exit_app(proc)
        finally:browser.close()
    if geom:
        require(win.policy(worker)==geom.original,'Política residual')
    history=inspect_log(tmp)
    require(history['aplicadas']==history['restauradas'],'Revisar diario')
    if case in ('Windows','Simulacion','Personalizado','Rendimiento'):
        require(not history['aplicadas'],'Escritura imprevista')
    if not ram and ac:require(not history['aplicadas'],'Política inesperada en corriente')
    n=samples[-1]['mallas']
    joules=sum((x['W']+y['W'])/2*(y['seg']-x['seg']) for x,y in zip(samples,samples[1:])) if all(s['W'] is not None for s in samples) else None
    frames=web['after']['frames']-web['before']['frames']
    drop=web['after']['dropped']-web['before']['dropped']
    record=dict(bloque=idx,modo=case,brillo=brightness,plan=plan,duracion=total,bateria_inicio=samples[0]['bateria'],
        bateria_fin=samples[-1]['bateria'],entrada_usuario=samples[-1]['entrada_usuario'],mallas=n,mallas_s=n/total,
        cpu_blender_s=duration_bg,cpu_pulso_s=duration_app,lecturas=len(web['rows']),web_ms=web['ms'],
        cuadros=frames,perdidos=drop,wh=joules/3600 if joules else None,ram_reserva=maxram,
        recuperacion_s=recovery if recovery and recovery>.5 else None,**history)
    lat=[dict(bloque=idx,modo=case,t_ms=x[0],carga_ms=x[1],presentacion_ms=x[2],articulos=x[3]) for x in web['rows']]
    print(f"Completado · {frames-drop}/{frames} cuadros · {n} mallas · {history}",flush=True)
    return record,samples,lat

def main():
    parser=argparse.ArgumentParser()
    parser.add_argument("scene",choices=["piloto","normal","ram","bateria"])
    parser.add_argument("--blender",action="store_true",help="Solo con autorización para la copia aislada de Blender")
    parser.add_argument("--desde",type=int,default=1)
    parser.add_argument("--hasta",type=int,default=18)
    args=parser.parse_args()
    require(1<=args.desde<=args.hasta<=18,"Intervalo")
    require(not win.find('PulsoDesktopPhase1','PULSO'),'Cerrar PULSO antes de la prueba')
    require(win.energy()[0]==int(args.scene!='bateria'),'Fuente distinta de la prevista')
    code=f'{args.scene}-{datetime.now():%Y%m%d-%H%M%S}'
    tmp=TOOLS/code
    results=ROOT/'mediciones'/'Cotidiano'/code
    results.mkdir(parents=True)
    tmp.mkdir(parents=True)
    print(code,flush=True)
    geom=Geometry(tmp) if args.blender else None
    seconds=dict(piloto=8,normal=24,ram=36,bateria=65)[args.scene]
    runs=[(i+1,PROFILES[x]) for i,x in enumerate(sum(ORDER,[])) if args.desde<=i+1<=args.hasta]
    pages=win.Pages()
    require(win.awaken(0x80000003),'Estado temporal de ejecución')
    meta=dict(inicio=datetime.now().isoformat(),segundos=seconds,condiciones=runs,pulso=digest(EXE),blender=bool(geom),navegador='Chrome')
    (results/'serie.json').write_text(json.dumps(meta,indent=2))
    blocks=[];trace=[];lat=[]
    try:
        if geom:geom.start()
        if geom:
            geom.map[0]=1
            sleep(4)
            geom.map[0]=0
            require(geom.work()>0,'Sin trabajo 3D')
        for i,case in runs:
            browser=Browser(tmp/f'web{i}')
            record,rows,times=take(case,browser,geom,pages,tmp/f'b{i}',args.scene,seconds,i)
            blocks.append(record);trace.extend(rows);lat.extend(times)
            save(results/'bloques.csv',blocks)
            save(results/'muestras.csv',trace)
            save(results/'latencias.csv',lat)
        meta['fin']=datetime.now().isoformat()
        (results/'serie.json').write_text(json.dumps(meta,indent=2))
    finally:
        win.awaken(0x80000000)
        pages.finish()
        if geom:geom.close()

if __name__=='__main__':main()
