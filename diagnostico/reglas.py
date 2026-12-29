"""Hipótesis observacionales. Se evalúan por escenario; no hay actuadores."""
from procesar import num,avg
from statistics import median

def paired(rows):
    """Contraste descriptivo dentro de cada pasada, sin duplicar segundos."""
    blocks={}
    for r in rows:
        if num(r.get('ms_en_tiron')) is None:continue
        blocks.setdefault((r.get('serie'),r.get('bloque')),[]).append(r)
    for (series,index),intervals in blocks.items():
        for k in ('disco_cola','disco_s_op','disco_lectura_Bs','pag_entrada_s','lecturas_pag_s',
                  'libre_MiB','margen_MiB','cpu_pct','gpu_pct','juego_shared_MiB'):
            groups=[[],[]]
            for r in intervals:
                value=num(r.get(k))
                if value is not None:groups[int(float(r['ms_en_tiron'])>0)].append(value)
            a,b=groups
            if a and b:
                yield dict(serie=series,bloque=index,indicador=k,seg_sin=len(a),seg_con=len(b),
                           mediana_sin=median(a),mediana_con=median(b),aumenta=int(median(b)>median(a)))

def evaluate(rows,blocks):
    result=[]
    def add(label,level,evidence):
        result.append(dict(area=label,confianza=level,evidencia=evidence))
    def data(k):return [num(r.get(k)) for r in rows if num(r.get(k)) is not None]
    def mean(k):return avg(data(k))
    def fmt(v):return 's/d' if v is None else f'{v:.2f}'
    def bmean(k):return avg(num(b.get(k)) for b in blocks)
    def part(vals):
        return 100*sum(vals)/len(vals) if vals else None
    def rate(k,t):return part([v>=t for v in data(k)])
    def high(x,t):return x is not None and x>=t
    def low(x,t):return x is not None and x<=t
    cpu=rate('cpu_pct',90)
    busy=bmean('ms_gpu')
    mean_ms=bmean('media_ms')
    ratio=100*busy/mean_ms if mean_ms and busy is not None else None
    gpu_key='gpu_pct' if data('gpu_pct') else 'motor_3d_pct'
    gpu=rate(gpu_key,95)
    cores=[]
    for r in rows:
        loads=[num(v) for k,v in r.items() if k.startswith('cpu_') and k[4:].isdigit() and num(v)!=None]
        if loads:cores.append(max(loads))
    peaks=part([x>=95 for x in cores])
    def change(test):
        yes=[];no=[]
        for r in rows:
            peak=num(r.get('max_ms'))
            flag=test(r)
            if flag is not None and peak is not None:
                (yes if flag else no).append(peak)
        if min(len(yes),len(no))<5 or median(no)<=0:return None
        return 100*(median(yes)/median(no)-1)
    def threshold(r,key,value):
        v=num(r.get(key))
        return None if v is None else v>=value
    def saturated(r):
        loads=[num(x) for k,x in r.items() if k.startswith('cpu_') and k[4:].isdigit() and num(x) is not None]
        return max(loads)>=95 if loads else None
    by_cpu=change(lambda r:threshold(r,'cpu_pct',90))
    by_core=change(saturated)
    add('CPU global','media' if high(cpu,25) and low(gpu,20) and high(by_cpu,10) else 'insuficiente',
        f'{fmt(cpu)} % de muestras con CPU ≥90 %. GPU ≥95 % en {fmt(gpu)} %. Cambio del máximo típico {fmt(by_cpu)} %.')
    add('Hilo lógico','media' if high(peaks,30) and low(gpu,30) and high(by_core,10) else 'insuficiente',
        f'{fmt(peaks)} % de intervalos con algún lógico ≥95 %. GPU ≥95 % en {fmt(gpu)} %. Cambio del máximo típico {fmt(by_core)} %. No identifica el hilo principal.')
    add('GPU','alta' if high(gpu,70) and high(ratio,85) else 'media' if high(gpu,40) and high(ratio,70) else 'insuficiente',
        f'{fmt(gpu)} % de muestras con GPU ≥95 % ({gpu_key}). GPUBusy medio {fmt(busy)} ms frente a {fmt(mean_ms)} ms por cuadro.')
    vfree=data('libre_vram_MiB')
    vr=[float(r['libre_vram_MiB'])/(float(r['libre_vram_MiB'])+float(r['vram_MiB'])) for r in rows
        if num(r.get('libre_vram_MiB')) is not None and num(r.get('vram_MiB'))]
    shared=data('juego_shared_MiB')
    growing=len(shared)>5 and median(shared[-5:])>1.1*median(shared[:5])
    add('VRAM','media' if vr and median(vr)<.05 and growing else 'insuficiente',
        f'Mínimo libre {fmt(min(vfree,default=None))} MiB. Compartida media {fmt(avg(shared))} MiB. Comparar adaptadores antes de atribuir.')
    pressure=rate('ram_pct',90)
    pages=data('pag_entrada_s')
    margins=data('margen_MiB')
    add('Presión RAM','alta' if high(pressure,50) and pages and median(pages)>0 else 'media' if high(pressure,20) and margins and min(margins)<min(data('libre_MiB') or [0]) else 'insuficiente',
        f'{fmt(pressure)} % de muestras con RAM ≥90 %. Mediana {fmt(median(pages) if pages else None)} páginas/s de entrada. Margen de compromiso mínimo {fmt(min(margins,default=None))} MiB. Sin causalidad.')
    disk=part([x<10 for x in data('disco_inactivo_pct')])
    queue=mean('disco_cola')
    pairs=list(paired(rows))
    def contrast(k):
        changes=[r['aumenta'] for r in pairs if r['indicador']==k]
        return sum(changes),len(changes)
    q,nq=contrast('disco_cola')
    lat,nlat=contrast('disco_s_op')
    reads,nreads=contrast('lecturas_pag_s')
    burst=nq>=3 and nlat>=3 and q/nq>=.75 and lat/nlat>=.75
    add('Almacenamiento','media' if burst or (high(disk,20) and high(queue,1)) else 'insuficiente',
        f'{fmt(disk)} % de muestras con más de 90 % de actividad. Cola media {fmt(queue)}. En segundos con tirón aumentan las medianas de cola en {q}/{nq} bloques, latencia en {lat}/{nlat} y lecturas por fallos en {reads}/{nreads}. Asociación temporal sin atribución al PID.')
    flags=data('limites_nvml')
    thermal=sum(bool(int(x)&0x60) for x in flags)
    flagged=[num(r.get('gpu_MHz')) for r in rows if int(num(r.get('limites_nvml')) or 0)&0x60 and num(r.get('gpu_MHz'))]
    normal=[num(r.get('gpu_MHz')) for r in rows if num(r.get('limites_nvml')) is not None and not int(float(r['limites_nvml']))&0x60 and num(r.get('gpu_MHz'))]
    slower=len(flagged)>=3 and normal and median(flagged)<.9*median(normal)
    add('Temperatura GPU','media' if slower else 'baja' if thermal else 'insuficiente',
        f'Indicadores térmicos {thermal}/{len(flags)}. Frecuencia mediana con y sin indicador {fmt(median(flagged) if flagged else None)} y {fmt(median(normal) if normal else None)} MHz. Máximo {fmt(max(data("gpu_C"),default=None))} °C. CPU sin sensor validado.')
    bands=[(i,bmean(k)) for i,k in enumerate(('simple_refresco_pct','doble_refresco_pct','triple_refresco_pct'),1)]
    count,cadence=max(((i,v) for i,v in bands if v is not None),key=lambda x:x[1],default=('s/d',None))
    sync=bmean('sync_intervalo')
    add('Sincronización','media' if high(cadence,70) and high(sync,1) else 'insuficiente',
        f'{fmt(cadence)} % a ±0,5 ms de {count} intervalos de refresco. SyncInterval medio {fmt(sync)}.')
    fps=data('fps')
    cv=(max(fps)-min(fps))/avg(fps) if fps and avg(fps) else None
    add('Límite FPS','baja' if low(cv,.1) and low(gpu,30) else 'insuficiente',
        f'FPS por segundo {min(fps,default="s/d")} a {max(fps,default="s/d")}. GPU ≥95 % en {fmt(gpu)} %. No acredita un tope.')
    others=[float(r['cpu_pct'])-float(r['juego_cpu_pct']) for r in rows if num(r.get('cpu_pct'))!=None and num(r.get('juego_cpu_pct'))!=None]
    def other(r):
        x,y=num(r.get('cpu_pct')),num(r.get('juego_cpu_pct'))
        return x-y>=20 if x is not None and y is not None else None
    by_others=change(other)
    add('Segundo plano','media' if high(avg(others),20) and high(cpu,25) and high(by_others,10) else 'insuficiente',
        f'Diferencia CPU total y del PID {fmt(avg(others))} puntos. CPU ≥90 % en {fmt(cpu)} %. Cambio del máximo típico {fmt(by_others)} %. Incluye el SO y otros procesos del juego.')
    return result
