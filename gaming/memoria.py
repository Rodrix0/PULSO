"""Análisis retrospectivo por episodio. Nunca consulta procesos del equipo."""
from collections import defaultdict,Counter
import csv,math,statistics as st,hashlib
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
DATA=ROOT/'mediciones'
IN=DATA/'Fase3_2/analisis'
OUT=DATA/'Fase3_3/memoria'
SIGNALS='libre_MiB margen_MiB compromiso_GiB limite_GiB compresion_res_MiB pag_entrada_s pag_salida_s lecturas_pag_s lectura_MB_s escritura_MB_s disco_cola disco_ms_op cpu_pct gpu_pct juego_res_MiB juego_shared_MiB max_ms fps'.split()
def read(p):
    with p.open(encoding='utf-8-sig',newline='') as f:yield from csv.DictReader(f)
def write(name,rows):
    with (OUT/(name+'.csv')).open('w',encoding='utf8',newline='') as f:
        writer=csv.DictWriter(f,list(dict.fromkeys(k for r in rows for k in r)))
        writer.writeheader()
        writer.writerows(rows)
def index(r):return r['serie'],r['bloque']
def norm(r):
    row={k:float(r[k]) if r.get(k) else None for k in SIGNALS+['ms_en_tiron']}
    for k,source,factor in [('compromiso_GiB','commit_B',2**30),('limite_GiB','limite_B',2**30),
        ('lectura_MB_s','disco_lectura_Bs',1e6),('escritura_MB_s','disco_escritura_Bs',1e6),
        ('disco_ms_op','disco_s_op',.001)]:
        if r.get(source):row[k]=float(r[source])/factor
    return dict(seg=int(r['seg']),**row)
def windows(rows,start,end):
    left,right=math.floor(start),math.ceil(end)
    return rows[max(left-5,0):left],rows[left:right],rows[right:right+5]
def clean(rows):return all(r['ms_en_tiron']==0 for r in rows)
def control(rows,target,avoid):
    n=len(target)
    if not n:return []
    options=[rows[i:i+n] for i in range(len(rows)-n+1)]
    return min((v for v in options if clean(v) and not any(r['seg'] in avoid for r in v)),
               key=lambda v:abs(v[0]['seg']-target[0]['seg']),default=[])
def med(rows,k):
    vals=[r[k] for r in rows if r[k] is not None]
    return st.median(vals) if vals else None

def forecast():
    # Un ejemplo por segundo con cinco segundos previos sin tirón.
    # Cada umbral se ajusta sin mirar el bloque que va a evaluarse.
    groups=defaultdict(list)
    for r in read(IN/'segundos.csv'):
        if r['valido']=='1':groups[(r['escenario'],*index(r))].append(norm(r))
    examples=[]
    for (scene,series,b),rows in groups.items():
        for i in range(5,len(rows)):
            window=rows[i-5:i]
            if not clean(window):continue
            examples.append(dict(escenario=scene,serie=series,bloque=b,seg=i+1,
                tiron=int(rows[i]['ms_en_tiron']>0),**{k:med(window,k) for k in SIGNALS}))
    write('ejemplos',examples)
    results=[];folds=[]
    for scene in sorted({r['escenario'] for r in examples}):
        subset=[r for r in examples if r['escenario']==scene]
        for k in SIGNALS:
            low=k in ['libre_MiB','margen_MiB','fps','gpu_pct']
            tp=fp=tn=fn=0
            for key in sorted({index(r) for r in subset}):
                train=[r[k] for r in subset if index(r)!=key and r[k] is not None]
                if len(train)<5:continue
                q=st.quantiles(train,n=4,method='inclusive')[0 if low else 2]
                folds.append(dict(escenario=scene,serie=key[0],bloque=key[1],indicador=k,
                                  direccion='menor' if low else 'mayor',umbral=q,n=len(train)))
                for x in subset:
                    if index(x)!=key or x[k] is None:continue
                    alarm=x[k]<q if low else x[k]>q
                    if alarm and x['tiron']:tp+=1
                    elif alarm:fp+=1
                    elif x['tiron']:fn+=1
                    else:tn+=1
            if tp+tn+fp+fn:
                results.append(dict(escenario=scene,indicador=k,aciertos=tp,falsas=fp,
                    omisiones=fn,negativos=tn,precision=tp/(tp+fp) if tp+fp else None,
                    sensibilidad=tp/(tp+fn) if tp+fn else None,base=(tp+fn)/(tp+fn+fp+tn)))
    write('umbrales',folds);write('anticipacion',results)
def analyse():
    OUT.mkdir(exist_ok=True,parents=True)
    inventory=[]
    for folder in [DATA/'Fase3_1',DATA/'Fase3_2']:
        for path in sorted(folder.rglob('*.csv')):
            raw=path.read_bytes()
            inventory.append(dict(archivo=path.relative_to(ROOT).as_posix(),bytes=len(raw),
                                  filas=max(0,len(raw.splitlines())-1),sha256=hashlib.sha256(raw).hexdigest()))
    write('fuentes',inventory)
    blocks=defaultdict(list)
    for r in read(IN/'segundos.csv'):
        if r['valido']=='1':blocks[index(r)].append(norm(r))
    events=list(read(IN/'tirones.csv'))
    detail=[];summary=[];pairs=[];freeze=[]
    for i,e in enumerate(events,1):
        rows=blocks[index(e)]
        t=float(e['inicio_s'])
        before,during,after=windows(rows,t,t+float(e['duracion_ms'])/1000)
        tag=dict(evento=i,**e)
        summary.append(dict(**tag,previos=len(before),posteriores=len(after),
                       otros_pre=int(not clean(before)),otros_post=int(not clean(after))))
        for label,segment in [('antes',before),('durante',during),('despues',after)]:
            for j,row in enumerate(segment):
                detail.append(dict(**tag,fase=label,relativo=j-len(before) if label=='antes' else j+(label=='despues'),**row))
        if float(e['pico_ms'])==max(float(x['pico_ms']) for x in events):
            freeze=detail[-(len(before)+len(during)+len(after)):]
        for label,part in [('antes',before),('despues',after),('ultimo',before[-1:]),('durante',during)]:
            # Control de igual longitud sin superposición, en la misma pasada.
            comparable=control(rows,part,{r['seg'] for r in part+during})
            summary[-1]['control_'+label]=comparable[0]['seg'] if comparable else None
            if not comparable:continue
            for k in SIGNALS:
                a,b=med(part,k),med(comparable,k)
                if a is None or b is None:continue
                pairs.append(dict(**tag,fase=label,n=len(part),limpia=int(clean(part)),
                      desde=part[0]['seg'],control_desde=comparable[0]['seg'],
                      indicador=k,observado=a,control=b,diferencia=a-b))
    write('episodios',summary);write('ventanas',detail);write('congelamiento',freeze);write('pares',pairs)
    totals=[]
    for label in ['antes','despues','ultimo','durante']:
        for k in SIGNALS:
            subset=[x for x in pairs if x['indicador']==k and x['fase']==label and
                    (label=='durante' or (x['limpia'] and x['n']==(1 if label=='ultimo' else 5)))]
            if not subset:continue
            # El resumen por bloque pondera las pasadas por igual.
            diffs=defaultdict(list)
            for x in subset:diffs[index(x)].append(x['diferencia'])
            totals.append(dict(fase=label,indicador=k,pares=len(subset),bloques=len(diffs),
                observado=med(subset,'observado'),control=med(subset,'control'),delta_pareada=med(subset,'diferencia'),
                aumentos=sum(x['diferencia']>0 for x in subset),descensos=sum(x['diferencia']<0 for x in subset),
                bloques_aumento=sum(st.median(v)>0 for v in diffs.values()),
                bloques_descenso=sum(st.median(v)<0 for v in diffs.values())))
    write('resumen',totals)
    forecast()
    print(len(inventory),'CSV',len(events),'eventos',len(detail),'filas')
    for label in ['previos','posteriores']:print(label,Counter(x[label] for x in summary))
if __name__=='__main__':analyse()
