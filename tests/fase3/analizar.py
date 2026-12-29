"""Análisis fuera del juego. Python estándar. Conserva los CSV de origen."""
import csv, json, sys, math
from collections import Counter
from pathlib import Path
from statistics import mean,median,pstdev

def read(path):
    with path.open(encoding='utf-8-sig',newline='') as file:
        return list(csv.DictReader(file))
def save(path,rows):
    with path.open('w',encoding='utf8',newline='') as f:
        w=csv.DictWriter(f,fieldnames=rows[0])
        w.writeheader()
        w.writerows(rows)
def valid(r,key):
    return r.get(key) not in (None,'NA','','N/A','nan')
def values(items,key):
    return [float(r[key]) for r in items if valid(r,key)]
def avg(items,key):
    nums=values(items,key)
    return mean(nums) if nums else None
def percentile(vals,p):
    return sorted(vals)[math.ceil(p*len(vals))-1]
def low(vals,f):
    return 1000/mean(sorted(vals,reverse=True)[:math.ceil(f*len(vals))])
def framestats(ts,seconds):
    return dict(cuadros=len(ts),fps=len(ts)/seconds,tiempo_total_ms=sum(ts),promedio_ms=mean(ts),
                low1=low(ts,.01),low01=low(ts,.001),mediana_ms=median(ts),
                p95_ms=percentile(ts,.95),p99_ms=percentile(ts,.99),max_ms=max(ts),
                desv_ms=pstdev(ts),cv_pct=100*pstdev(ts)/mean(ts),
                mas_33=sum(t>1000/30 for t in ts),mas_50=sum(t>50 for t in ts))
def hardware(rows):
    metrics=['cpu_pct','juego_cpu_pct','pulso_privada_MiB','python_cpu_pct','pm_cpu_pct','rend_cpu_pct','MHz_base',
             'gpu_pct','gpu_MHz','gddr_MHz','gpu_C','gpu_mW','motor_3d_pct','controlador_mem_pct',
             'vram_MiB','libre_vram_MiB','juego_ded_MiB','juego_shared_MiB','juego_privada_MiB',
             'usada_MiB','libre_MiB','ram_pct','pag_entrada_s','pag_salida_s','disco_inactivo_pct',
             'disco_lectura_Bs','disco_escritura_Bs','disco_cola','disco_s_op','medicion_ms']
    cores=[f'cpu_{i:02}' for i in range(16)]
    result={key:avg(rows,key) for key in metrics+cores}
    result['cpu_MHz_estimado']=mean(float(r['rend_cpu_pct'])*float(r['MHz_base'])/100 for r in rows if valid(r,'rend_cpu_pct'))
    for key in ['ram_pct','gpu_C','vram_MiB','gpu_MHz','disco_cola','disco_s_op','pag_entrada_s','medicion_ms']:
        result[key+'_max']=max(values(rows,key),default=None)
    for key in ['libre_MiB','libre_vram_MiB','compromiso_libre_MiB']:
        result[key+'_min']=min(values(rows,key),default=None)
    result['disco_ocupado_pct']=100-result['disco_inactivo_pct']
    for key,bit in [('termica_sw',32),('termica_hw',64),('potencia',4),('freno_hw',128),('slow_hw',8)]:
        result['muestras_'+key]=sum(bool(int(n)&bit) for n in values(rows,'limites_nvml'))
    result['muestras_gpu95']=sum(x>=95 for x in values(rows,'gpu_pct'))
    result['muestras_hilo95']=sum(max(float(r[k]) for k in cores if valid(r,k))>=95 for r in rows)
    return result

def analyze_capture(root,end_round):
    meta=json.loads((root/'serie.json').read_text())
    blocks=read(root/'bloques.csv')
    first=meta.get('desde_ronda',1)
    ids=list(range(3*(first-1)+1,3*end_round+1))
    blocks=[b for b in blocks if int(b['bloque']) in ids]
    assert [int(b['bloque']) for b in blocks]==ids
    samples=[s for s in read(root/'muestras.csv') if int(s['bloque']) in ids]
    pm=read(root/'cuadros.csv')
    assert len(samples)==60*len(ids) and len(pm)>1000
    assert all(int(r['ProcessID'])==meta['pid'] for r in pm)
    assert [r['modo'] for r in blocks]==[meta['orden'][i-1] for i in ids]
    assert all(len({x['modo'] for x in blocks[i:i+3]})==3 for i in range(0,len(ids),3))
    print('Columnas',list(pm[0]))
    counts=Counter(r['SwapChainAddress'] for r in pm)
    print('Cadenas',counts.most_common(5))
    chain=counts.most_common(1)[0][0]
    hz=meta['hz']
    stream=[r for r in pm if r['SwapChainAddress']==chain and valid(r,'CPUStartQPC')]
    assert int(stream[0]['CPUStartQPC'])<int(blocks[0]['desde'])
    assert int(stream[-1]['CPUStartQPC'])>int(blocks[-1]['hasta'])
    frames=[];seconds=[];summaries=[]
    for b in blocks:
        i=b['bloque']
        a,z=int(b['desde']),int(b['hasta'])
        tag=dict(bloque=i,ronda=b['ronda'],modo=b['modo'])
        events=[r for r in stream if a<=int(r['CPUStartQPC'])<z]
        sensors=[r for r in samples if r['bloque']==i]
        assert len(sensors)==60 and z-a==60*hz
        assert all(int(r['seg'])==j and abs((int(r['qpc'])-a)/hz-j)<.5
                   and r['modo']==b['modo'] for j,r in enumerate(sensors,1))
        assert b['prioridades_modificadas']=='0'
        visible=[]
        for r in stream:
            if not valid(r,'DisplayedTime') or not valid(r,'DisplayLatency'):continue
            t=(int(r['CPUStartQPC'])-a)/hz+float(r['DisplayLatency'])/1000
            if 0<=t<60 and float(r['DisplayedTime'])>0:
                visible.append(dict(**tag,t_s=t,ms=float(r['DisplayedTime'])))
        ts=[r['ms'] for r in visible]
        assert len(ts)>100 and 58000<sum(ts)<62000, (i,len(ts),sum(ts))
        frames.extend(visible)
        for j,m in enumerate(sensors,1):
            take=[r['ms'] for r in visible if j-1<=r['t_s']<j]
            seconds.append({**m,'fps_pantalla':len(take),'max_ms':max(take,default=None),
                            'p95_ms':percentile(take,.95) if take else None,'mas50':sum(x>50 for x in take)})
        gpu_key='GPUBusy' if 'GPUBusy' in events[0] else 'MsGPUBusy'
        summaries.append(dict(**tag,**framestats(ts,60),fps_producidos=len(events)/60,
            entrada_s=int(b['entrada_s']),sync_moda=Counter(r['SyncInterval'] for r in events).most_common(1)[0][0],
            permite_tearing_pct=100*sum(r['AllowsTearing']=='1' for r in events)/len(events),
            no_mostrados=sum(not valid(r,'DisplayedTime') for r in events),
            gpu_ocupada_ms=avg(events,gpu_key),cpu_ocupada_ms=avg(events,'CPUBusy'),
            cpu_pulso_pct=100*float(b['cpu_s_pulso'])/(16*60),**hardware(sensors)))
    return frames,seconds,summaries,samples,len(pm)

def run(root,*series):
    paths=[root/s for s in series]
    refs=[json.loads((p/'serie.json').read_text()) for p in paths]
    meta=refs[0]
    for r in refs:
        for key in ['sha256','presentmon','hz','segundos','orden','graphics','preparacion','estabilizacion']:
            assert r[key]==meta[key],key
    starts=[r.get('desde_ronda',1) for r in refs]
    assert starts[0]==1 and starts==sorted(set(starts))
    frames=[];seconds=[];summaries=[];samples=[];n=0
    for path,stop in zip(paths,starts[1:]+[4]):
        f,s,b,m,count=analyze_capture(path,stop-1)
        frames.extend(f);seconds.extend(s);summaries.extend(b);samples.extend(m);n+=count
    assert len(summaries)==9 and len(samples)==540
    save(root/'por_bloque.csv',summaries)
    save(root/'por_segundo.csv',seconds)
    save(root/'visibles.csv',frames)
    combined=[]
    for key in dict.fromkeys(meta['orden']):
        rows=[x for x in summaries if x['modo']==key]
        stats={k:avg(rows,k) for k in rows[0] if k not in ('bloque','ronda','modo')}
        for col in ('mas_33','mas_50','cuadros','no_mostrados','entrada_s'):
            stats[col]=sum(r[col] for r in rows)
        stats['max_ms']=max(r['max_ms'] for r in rows)
        stats.update(hardware([s for s in samples if s['modo']==key]))
        for col in ['fps','p95_ms','low1','low01']:
            ref=stats[col] if not combined else combined[0][col]
            stats['delta_pct_'+col]=100*(stats[col]/ref-1)
        combined.append(dict(modo=key,**stats))
    save(root/'por_modo.csv',combined)
    comparisons=[]
    for off in (0,3,6):
        group=summaries[off:off+3]
        ref=next(b for b in group if b['modo']=='Windows')
        for row in group:
            comparisons.append(dict(ronda=row['ronda'],modo=row['modo'],
                **{'delta_pct_'+k:100*(row[k]/ref[k]-1)
                   for k in ['fps','p95_ms','p99_ms','low1','low01','desv_ms']}))
    save(root/'por_ronda.csv',comparisons)
    cores=[]
    for item in read(root/'topologia.csv'):
        a,b=(f"cpu_{int(item[k]):02d}" for k in ('logico_a','logico_b'))
        for profile in combined:
            data=[r for r in samples if r['modo']==profile['modo']]
            load=[(float(r[a])+float(r[b]))/2 for r in data]
            cores.append(dict(**item,modo=profile['modo'],media_pct=mean(load),p95_pct=percentile(load,.95),
                              pico_pct=max(load),media_a_pct=avg(data,a),media_b_pct=avg(data,b)))
    save(root/'por_nucleo.csv',cores)
    print('Comprobados',n,len(frames),len(samples))
if __name__=='__main__':run(Path(sys.argv[1]),*sys.argv[2:])
