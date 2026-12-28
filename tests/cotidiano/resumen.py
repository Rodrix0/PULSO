"""Resumen por condición. Admite varios directorios si se reanudó una serie."""
from collections import Counter
from pathlib import Path
from statistics import mean,median
import sys,csv,math,json

def read(folder,file):
    def parse(x):
        if not x:return None
        try:return float(x)
        except ValueError:return x
    with (Path(folder)/file).open(encoding='utf8') as f:
        return [{k:parse(v) for k,v in r.items()} for r in csv.DictReader(f)]

def group(folders):
    rows={k:sum([read(d,k+'.csv') for d in folders],[]) for k in ['bloques','muestras','latencias']}
    blocks=rows['bloques']
    assert len(set(b['bloque'] for b in blocks))==len(blocks)
    def col(r,k):
        return [x[k] for x in r if x[k] is not None]
    def median_ms(r):return median(col(r,'presentacion_ms'))
    def p95(r):
        a=sorted(col(r,'presentacion_ms'))
        return a[math.ceil(.95*len(a))-1]
    def summarize(blocks):
        ids=set(col(blocks,'bloque'))
        samples=[r for r in rows['muestras'] if r['bloque'] in ids and r['cpu'] is not None]
        lat=[r for r in rows['latencias'] if r['bloque'] in ids]
        assert len(lat)==sum(col(blocks,'lecturas'))
        assert sum(col(blocks,'aplicadas'))==sum(col(blocks,'restauradas'))
        wh=col(blocks,'wh')
        work=sum(col(blocks,'mallas'))
        valid=len(wh)==len(blocks)
        seconds=sum(col(blocks,'duracion'))
        return dict(n=len(blocks),carga=median(col(lat,'carga_ms')),respuesta=median_ms(lat),p95=p95(lat),
            cpu=mean(col(samples,'cpu')),ram=mean(col(samples,'usada_MiB')),libre=mean(col(samples,'libre_MiB')),
            ram_pico=max(col(samples,'ram_pct')),libre_min=min(col(samples,'libre_MiB')),
            pg_in=mean(col(samples,'entrada_s')),pg_out=mean(col(samples,'salida_s')),
            lecturas_s=mean(col(samples,'lecturas_s')),pg_pico=max(col(samples,'entrada_s')),
            webs=len(lat),cuadros=sum(col(blocks,'cuadros')),perdidas=sum(col(blocks,'perdidos')),
            mallas=work,mallas_s=work/seconds,previstas=sum(col(blocks,'previstas')),aplicadas=sum(col(blocks,'aplicadas')),
            restauradas=sum(col(blocks,'restauradas')),real_ram=sum(r['prioridad']==4 for r in samples),
            real_eco=sum(r['eco']=='(1, 1)' for r in samples),alto=sum(r['ram_pct']>88 for r in samples),
            W=sum(wh)*3600/seconds if valid else None,Wh=sum(wh) if valid else None,
            Wh_mil=sum(wh)*1000/work if valid and work else None,
            entradas=sum(col(blocks,'entrada_usuario')),ahorro=sum(col(samples,'ahorro')),
            bateria_min=min(col(samples,'bateria')),bateria_max=max(col(samples,'bateria')),
            rango_ms=[min(median_ms([r for r in lat if r['bloque']==i]) for i in ids),
                      max(median_ms([r for r in lat if r['bloque']==i]) for i in ids)])
    modes={k:summarize([r for r in blocks if r['modo']==k]) for k in dict.fromkeys(col(blocks,'modo'))}
    for metric in ['respuesta','p95','mallas_s','W','Wh_mil','carga','cpu']:
        for row in modes.values():
            a=modes['Windows'][metric]
            if a and row[metric] is not None:row['delta_'+metric]=100*(row[metric]/a-1)
    return dict(modos=modes,bloques=[dict(id=b['bloque'],modo=b['modo'],**summarize([b])) for b in blocks],
                brillos=list(set(col(blocks,'brillo'))),planes=list(set(col(blocks,'plan'))))
if __name__=='__main__':
    print(json.dumps(group(sys.argv[1:]),indent=2,ensure_ascii=False))
