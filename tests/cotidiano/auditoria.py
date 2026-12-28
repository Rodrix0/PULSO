"""Comprueba la matriz completa y contrasta el tramo final de RAM por ronda."""
from statistics import mean, median
from pathlib import Path
from resumen import group, read
import math, json, sys

def check(ok, message):
    if not ok:
        raise ValueError(message)

def audit(paths):
    metadata = [json.loads((Path(p)/'serie.json').read_text()) for p in paths]
    seconds = metadata[0]['segundos']
    check(seconds in [24,36], 'Solo series normales o RAM en corriente')
    check(len({m['pulso'] for m in metadata}) == 1 and
          all(m['segundos']==seconds and m['navegador']=='Chrome' and m['blender']
              for m in metadata), 'Series distintas')
    summary = group(paths)
    check(len(summary['brillos'])==len(summary['planes'])==1, 'Brillo o plan')
    checks = []
    for path, meta in zip(paths, metadata):
        blocks, samples, requests = [read(path, file+'.csv') for file in ('bloques','muestras','latencias')]
        for b in blocks:
            i, mode = b['bloque'], b['modo']
            check([i,mode] in meta['condiciones'], 'Orden')
            s = [r for r in samples if r['bloque']==i]
            l = [r for r in requests if r['bloque']==i]
            check(len(s)==seconds+1 and len(l)==seconds*4 and all(r['modo']==mode for r in s+l),
                  'Tamaño o modo de las series')
            check(all(r['articulos']==75 for r in l) and s[-1]['mallas']==b['mallas'], 'Trabajo')
            check(all(r['ac']==1 and r['bateria']==100 and r['ahorro']==0 and r['eco']=='(0, 0)'
                      and r['entrada_usuario']==0
                      for r in s), 'Fuente, carga, ahorro o EcoQoS')
            check(all(round(r['seg'])==k for k,r in enumerate(s)), 'Intervalos incompletos')
            changed = [r for r in s if r['prioridad']!=5]
            check(all(r['prioridad']==4 for r in changed) and bool(changed)==bool(b['aplicadas'])
                  and b['aplicadas']==b['restauradas'] and b['previstas']==b['sim_restauradas'],
                  'Prioridad o diario')
            check(not changed or (mode in ('Equilibrado','Ahorro') and seconds==36 and b['recuperacion_s']),
                  'Cambio fuera de las condiciones permitidas')
            tail = [r['presentacion_ms'] for r in l if r['t_ms']>(seconds-10)*1000]
            check(len(tail)==40, 'Ventana de navegación')
            checks.append(dict(id=int(i), modo=mode, ronda=1+(int(i)-1)//6,
                alta=sum(r['ram_pct']>88 for r in s[1:]), regulada=len(changed),
                recuperacion=b['recuperacion_s'], entrada=b['entrada_usuario'],
                final_regulado=all(r['prioridad']==4 for r in s[-11:]),
                final_mallas_s=(s[-1]['mallas']-s[-11]['mallas'])/(s[-1]['seg']-s[-11]['seg']),
                final_p50=median(tail), final_p95=sorted(tail)[math.ceil(len(tail)*.95)-1]))
    check(sorted(r['id'] for r in checks)==list(range(1,19)), 'Matriz incompleta')
    pairs = []
    for j in (1,2,3):
        rows = {r['modo']:r for r in checks if r['ronda']==j}
        check(len(rows)==6 and set(rows)==set(summary['modos']), 'Condiciones incompletas')
        base = rows['Windows']
        for r in rows.values():
            if base['alta']==r['alta']==36 and r['final_regulado']:
                pair = dict(id=r['id'], base=base['id'])
                for k in ('final_mallas_s','final_p50','final_p95'):
                    pair['delta_'+k]=100*(r[k]/base[k]-1)
                pairs.append(pair)
    return dict(detalle=checks, pares=pairs,
                cambios_medios={k:mean(p[k] for p in pairs) for k in pairs[0] if k.startswith('delta_')} if pairs else {})
if __name__=='__main__':
    print(json.dumps(audit(sys.argv[1:]), indent=2))
