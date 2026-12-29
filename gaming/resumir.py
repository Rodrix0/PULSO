"""CPU sobre la capacidad total del equipo, conjuntos residentes en MB decimales."""
import csv
from collections import Counter
from pathlib import Path
from statistics import mean

ROOT=Path(__file__).resolve().parents[1]/'mediciones/Fase3_3'
def load(file):
    with file.open(encoding='utf8',newline='') as f:return list(csv.DictReader(f))
def save(name,rows):
    with (ROOT/name).open('w',encoding='utf8',newline='') as f:
        w=csv.DictWriter(f,rows[0]);w.writeheader();w.writerows(rows)
def summarize(label,role,rows):
    cpu=seconds=0.
    for a,b in zip(rows,rows[1:]):
        dt=float(b['seg'])-float(a['seg'])
        # No atribuir consumo de intervalos excluidos o perdidos.
        if dt>3:continue
        seconds+=dt
        cpu+=(float(b['cpu_s'])-float(a['cpu_s']))/int(b['logicos'])
    mem=[float(r['ws_MB']) for r in rows]
    return dict(etapa=label,rol=role,muestras=len(mem),seg=seconds,cpu_pct=100*cpu/seconds if seconds else None,
                media_MB=mean(mem),max_MB=max(mem),handles_inicio=rows[0]['handles'],handles_fin=rows[-1]['handles'])
def main():
    field=ROOT/'campo'
    samples=load(field/'coste.csv')
    events=load(field/'PULSO-Gaming/eventos.csv')
    for r in events:
        if r['estado']=='Confirmado':print(r['exe'],r['desde_foco_ms'],'ms')
    print('Ignoradas',Counter(r['exe'] for r in events if r['estado']=='Ignorada'))
    active=None
    for s in samples:
        t=float(s['seg'])*1000
        while events and float(events[0]['ms'])<=t:
            event=events.pop(0)
            if event['estado']=='Activa':active=event['exe']
            elif active==event['exe'] and event['estado'] in ['Finalizada','Fondo']:active=None
        s['active']=active
    out=[]
    # Ventanas predefinidas para el registro del 28 de diciembre.
    for label,a,b in [('espera',2,60),('cambios y detección',64,96),('dos sesiones',264,312),('tras cierre',340,1198),('total',0,1202)]:
        rows=[s for s in samples if a<=round(float(s['seg']))<=b]
        out.append(summarize(label,'detector',rows))
    for name in ['Subnautica.exe','Gang Beasts.exe']:
        out.append(summarize(name,'detector',[s for s in samples if s['active']==name]))
    for label in ['antes','despues']:
        p=ROOT/'reposo'/label/'coste.csv'
        if not p.exists():continue
        rows=load(p)
        for role in sorted({r['rol'] for r in rows}):
            out.append(summarize(label,role,[r for r in rows if r['rol']==role]))
        if label=='despues':
            totals=[]
            for a,b in zip(rows[::2],rows[1::2]):
                totals.append({**a,**{k:float(a[k])+float(b[k]) for k in ['ws_MB','cpu_s','handles']}})
            out.append(summarize(label,'suma conservadora',totals))
    save('coste_resumen.csv',out)
if __name__=='__main__':main()
