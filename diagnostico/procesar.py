"""Adaptador de trazas PresentMon v2 con QPC. No conoce títulos ni tiendas."""
import csv,sys,json,math,subprocess,time,statistics as st
from pathlib import Path
from collections import Counter
ROOT=Path(__file__).resolve().parents[1]
BASE=ROOT/'mediciones/Fase3_2'
BIN=Path(__file__).parent/'target/release/pulso-metricas.exe'
def read(f):
    with f.open(encoding='utf-8-sig',newline='') as src:yield from csv.DictReader(src)
def write(f,data):
    headers=list(dict.fromkeys(k for row in data for k in row))
    with f.open('w',encoding='utf8',newline='') as dst:
        w=csv.DictWriter(dst,headers)
        if headers:w.writeheader();w.writerows(data)
def num(x):
    try:
        n=float(x)
        if math.isfinite(n):return n
    except (TypeError,ValueError):pass
def avg(vals):
    a=[x for x in vals if x is not None]
    return st.mean(a) if a else None
def affected(spikes,secs):
    buckets=[0.]*secs
    for e in spikes:
        start=float(e['inicio_s'])
        end=min(secs,start+float(e['duracion_ms'])/1000)
        for i in range(int(start),math.ceil(end)):
            buckets[i]+=1000*max(0,min(end,i+1)-max(start,i))
    return buckets
def rust(frames,secs,drops=None,generated=None,factor=2):
    cmd=[str(BIN),str(secs),str(factor),*[str(x) if x is not None else '-' for x in (drops,generated)]]
    raw=''.join(f'{a},{b}\n' for a,b in frames)
    start=time.perf_counter()
    r=subprocess.run(cmd,input=raw,stdout=subprocess.PIPE,check=True,text=True,timeout=30)
    ms=(time.perf_counter()-start)*1000
    lines=r.stdout.splitlines()
    return next(csv.DictReader(lines[:2])),list(csv.DictReader(lines[2:])),ms

def events(path,meta,b):
    start,end,hz=int(b['desde']),int(b['hasta']),meta['hz']
    seconds=int(b['seg'])
    if end-start!=seconds*hz or not 1<=seconds<=300:raise ValueError('Reloj')
    if not path.is_file():return [],{},'sin_traza'
    # Dos recorridos acotados. No guardar una traza completa en memoria.
    def rows():
        for r in read(path):
            if r.get('ProcessID')!=str(meta['pid']) or not r.get('CPUStartQPC','').isdigit():continue
            yield (int(r['CPUStartQPC'])-start)/hz,r
    chains=Counter()
    for t,r in rows():
        if 0<=t<seconds:chains[r.get('SwapChainAddress')]+=1
        if len(chains)>128:return [],{},'demasiadas_cadenas'
    if not chains:return [],{},'sin_datos_QPC'
    chain,n=chains.most_common(1)[0]
    if n<.90*sum(chains.values()):return [],{},'cadena_ambigua'
    shown=[];app=[];busy=[];sync=[];tear=[];types=[];hidden=0;missing=False
    for t,r in rows():
        if r.get('SwapChainAddress')!=chain:continue
        d=num(r.get('DisplayedTime'))
        latency=num(r.get('DisplayLatency'))
        if 0<=t<seconds:
            app.append((t,num(r.get('FrameTime'))))
            busy.append(num(r.get('GPUBusy')))
            sync.append(num(r.get('SyncInterval')))
            tear.append(num(r.get('AllowsTearing')))
            if r.get('DisplayedTime')=='NA':hidden+=1
            elif d is None or latency is None:missing=True
        if d is not None and latency is not None and d>0:
            visible=t+latency/1000
            if 0<=visible<seconds:
                shown.append((visible,d))
                types.append(r.get('FrameType','').lower())
        if max(len(app),len(shown))>120000:raise ValueError('Reducir la duración del bloque')
    def concentration(seq,multiple=2):
        refresh=meta.get('pantalla',[0,0,None])[-1] or meta.get('graphics',{}).get('RefreshRate')
        if not refresh or refresh<=1 or not seq:return None
        return 100*sum(abs(t-1000*multiple/refresh)<.5 for t in seq)/len(seq)
    times=[d for t,d in app if d and d>0]
    stats=dict(eventos_cpu=n,fps_inicios=n/seconds,ms_gpu=avg(busy),sync_intervalo=avg(sync),
               tearing=avg(tear),doble_refresco_cpu_pct=concentration(times))
    if shown and not missing:
        shown.sort()
        ts=[x[1] for x in shown]
        coverage=sum(ts)/(1000*seconds)
        stats.update(cobertura=coverage)
        if not .97<=coverage<=1.03:
            if len(times)==n and .97<=sum(times)/(1000*seconds)<=1.03:
                return app,stats,'inicio_CPU'
            return [],stats,'cobertura_incompleta'
        stats.update(simple_refresco_pct=concentration(ts,1),doble_refresco_pct=concentration(ts),
                     triple_refresco_pct=concentration(ts,3))
        # NA significa no mostrado según la fuente, sin inferir su causa.
        stats['descartados']=hidden
        if all(k in ('application','intel xess-fg','amd afmf','nvidia dlss-fg') for k in types):
            stats['generados']=sum(k!='application' for k in types)
        return shown,stats,'pantalla'
    if len(times)==n and .97<=sum(times)/(1000*seconds)<=1.03:return app,stats,'inicio_CPU'
    return [],stats,'sin_tiempos_fiables'

def process(sources,dest):
    dest.mkdir(exist_ok=True,parents=True)
    blocks=[];all_seconds=[];stutters=[];points=[];others=[];seen=set()
    for scenario,folder,first,last in sources:
        if not scenario.isascii() or not scenario.replace('-','').replace('_','').isalnum():
            raise ValueError('Etiqueta de escenario')
        for b in read(folder/'bloques.csv'):
            idx=int(b['bloque'])
            if not first<=idx<=last:continue
            if (folder,idx) in seen or len(seen)>=90:raise ValueError('Bloque duplicado o más de 90 bloques')
            seen.add((folder,idx))
            tag=dict(escenario=scenario,serie=folder.name,bloque=idx,ronda=b['ronda'],modo=b['modo'])
            meta=json.loads((folder/('sesion.json' if (folder/'sesion.json').exists() else 'serie.json')).read_text())
            secs=int(b['seg'])
            if not 0<secs<=300:raise ValueError('Duración')
            sensors=[r for r in read(folder/'muestras.csv') if int(r['bloque'])==idx]
            if len(sensors)!=secs or any(int(x['seg'])!=i for i,x in enumerate(sensors,1)):raise ValueError('Intervalos')
            if (folder/'secundarios.csv').is_file():
                apps={}
                for a in read(folder/'secundarios.csv'):
                    if int(a['bloque'])!=idx:continue
                    apps.setdefault((a['proceso'],a.get('pid','')),[]).append(a)
                    if a['proceso']=='memory compression':
                        sensors[int(a['seg'])-1].setdefault('compresion_res_MiB',a.get('privada_MiB'))
                for (name,pid),rows in apps.items():
                    def values(k):
                        return [v for a in rows if (v:=num(a.get(k))) is not None]
                    ws=values('res_MiB') or values('privada_MiB')
                    others.append(dict(**tag,valido=b.get('valido','1'),proceso=name,pid=pid,
                                       segundos_observados=len(rows),cpu_pct_observada=avg(values('cpu_pct')),
                                       pico_priv_MiB=max(values('priv_MiB'),default=None),
                                       pico_res_MiB=max(ws,default=None)))
            frames,extra,source=events(folder/'cuadros.csv',meta,b)
            accepted=b.get('valido','1')
            result=dict(**tag,seg=secs,valido=accepted,fuente=source,**extra)
            intervals=[[] for _ in range(secs)]
            if frames:
                metrics,spikes,cost=rust(frames,secs,extra.get('descartados'),extra.get('generados'))
                result.update(metrics,rust_total_ms=cost)
                normalized=dest/'intervalos'
                normalized.mkdir(exist_ok=True)
                with (normalized/f'{folder.name}-{idx}.csv').open('w',newline='',encoding='utf8') as handle:
                    w=csv.writer(handle)
                    w.writerow(['tiempo_s','ms'])
                    w.writerows(frames)
                for e in spikes:stutters.append(dict(**tag,**e))
                for t,ms in frames:intervals[int(t)].append(ms)
                for i,times in enumerate(intervals):
                    if times:
                        points.append(dict(**tag,seg=i+1,mediana_ms=st.median(times),max_ms=max(times)))
            else:spikes=[]
            overlap=affected(spikes,secs)
            starts=Counter(int(float(e['inicio_s'])) for e in spikes)
            for i,sensor in enumerate(sensors):
                comp=num(sensor.get('commit_B'));limit=num(sensor.get('limite_B'))
                timing=intervals[i]
                all_seconds.append({**sensor,**tag,'valido':accepted,'fuente':source,
                    'juego_res_MiB':sensor.get('juego_res_MiB',sensor.get('juego_privada_MiB')),
                    'margen_MiB':(limit-comp)/1048576 if comp is not None and limit else num(sensor.get('compromiso_libre_MiB')),
                    'fps':len(timing) if frames else None,'max_ms':max(timing,default=None),
                    'tirones':starts[i] if frames else None,
                    'ms_en_tiron':overlap[i] if frames else None})
            blocks.append(result)
    write(dest/'bloques.csv',blocks)
    write(dest/'segundos.csv',all_seconds)
    write(dest/'tirones.csv',stutters)
    write(dest/'tiempos.csv',points)
    write(dest/'procesos.csv',others)
    for b in blocks:
        print(b['escenario'],b['bloque'],b['modo'],b['fuente'],b.get('fps'),b.get('tirones'),b['valido'])

if __name__=='__main__':
    spec=json.loads(Path(sys.argv[1]).read_text(encoding='utf8'))
    process([(s,ROOT/path,i,j) for s,path,i,j in spec],BASE/'analisis')
