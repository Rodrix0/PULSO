"""Tablas por modo, eventos, evidencia e imágenes SVG sin dependencias."""
from procesar import BASE,read,write,num,avg,rust
from reglas import evaluate,paired
from html import escape
from statistics import median
def key(x):return x['serie'],x['bloque']
def metrics(rows,k):
    return [v for r in rows if (v:=num(r.get(k))) is not None]
def chart(path,label,blocks,seconds,events,panels):
    width=1190
    height=100+len(panels)*163
    doc=[f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 0 {width} {height}">',
         '<rect width="100%" height="100%" rx="12" fill="#101e2d"/>',
         '<style>text{font-family:Segoe UI,sans-serif;fill:#e6f0fa;font-size:13px}.t{font-size:19px;font-weight:bold}.n{fill:#a4b9ca;font-size:12px}</style>']
    def text(x,y,t,cls=''):doc.append(f'<text x="{x}" y="{y}" class="{cls}">{escape(str(t))}</text>')
    text(22,30,label,'t')
    text(22,53,'Un punto por segundo · Las franjas rojas señalan tirones · Cada columna representa una pasada','n')
    for j,(title,fields) in enumerate(panels):
        top=104+j*163
        text(20,top-18,title)
        col=245
        allvals=[]
        for k,color,name in fields:
            doc.append(f'<rect x="{col}" y="{top-28}" width="10" height="10" fill="{color}"/>')
            text(col+16,top-18,name)
            col+=200
            allvals+=metrics(seconds,k)
        if not allvals:
            text(80,top+60,'Sin datos para esta señal')
            continue
        low,high=min(allvals),max(allvals)
        low=max(0,low-(high-low)*.12-0.1);high+=(high-low)*.12+.1
        for i in range(4):
            y=top+34*i
            text(10,y+5,round(high-(high-low)*i/3,1),'n')
            doc.append(f'<path stroke="#344a60" d="M74 {y}H1170"/>')
        bw=1096/len(blocks)
        for n,b in enumerate(blocks):
            x=74+n*bw
            data=[r for r in seconds if key(b)==key(r)]
            text(x+7,top+125,b['bloque']+' '+b['modo'][:4],'n')
            doc.append(f'<path stroke="#526375" d="M{x} {top}v104"/>')
            for e in events:
                if key(b)!=key(e):continue
                pos=x+bw*float(e['inicio_s'])/float(b['seg'])
                span=max(2,bw*float(e['duracion_ms'])/(1000*float(b['seg'])))
                doc.append(f'<rect fill="#ff7766" opacity=".38" x="{pos:.2f}" y="{top}" width="{span:.2f}" height="102"/>')
            for k,color,_ in fields:
                coords=[]
                for i,r in enumerate(data):
                    val=num(r.get(k))
                    if val is None:
                        if coords:doc.append(f'<polyline points="{" ".join(coords)}" stroke="{color}" stroke-width="1.5" fill="none"/>')
                        coords=[]
                        continue
                    coords.append(f'{x+bw*(i+.5)/len(data):.1f},{top+102*(high-val)/(high-low):.1f}')
                doc.append(f'<polyline points="{" ".join(coords)}" stroke="{color}" stroke-width="1.5" fill="none"/>')
    path.write_text('\n'.join(doc+['</svg>']),encoding='utf8')

def aggregate(dest):
    events=list(read(dest/'tirones.csv'))
    blocks=[b for b in read(dest/'bloques.csv') if b['valido']=='1']
    seconds=list(read(dest/'segundos.csv'))
    lookup={(key(r),r['seg']):r for r in read(dest/'tiempos.csv')}
    for r in seconds:
        r.update(lookup.get((key(r),r['seg']),{}))
        if num(r.get('disco_s_op')) is not None:
            r['disco_ms_op']=1000*float(r['disco_s_op'])
        for k in ('commit_B','limite_B'):
            if num(r.get(k)):r[k+'_GiB']=float(r[k])/2**30
    out=[];evidence=[];around=[];temporal=[];sensitivity=[]
    for scene in sorted({b['escenario'] for b in blocks}):
        bs=[b for b in blocks if b['escenario']==scene]
        ss=[s for s in seconds if s['escenario']==scene and s['valido']=='1']
        spikes=[e for e in events if e['escenario']==scene and e['serie'] and key(e) in {key(b) for b in bs}]
        for source in sorted({b['fuente'] for b in bs}):
            group=[b for b in bs if b['fuente']==source]
            matched=[r for r in ss if r['fuente']==source]
            means=metrics(group,'media_ms')
            if means:
                cutoff=2*median(means)
                for b in group:
                    trace=dest/'intervalos'/f"{b['serie']}-{b['bloque']}.csv"
                    if not trace.exists() or cutoff<=float(b['mediana_ms']):continue
                    frames=((float(r['tiempo_s']),float(r['ms'])) for r in read(trace))
                    alt,_,_=rust(frames,int(b['seg']),factor=cutoff/float(b['mediana_ms']))
                    sensitivity.append(dict(escenario=scene,fuente=source,serie=b['serie'],bloque=b['bloque'],
                        modo=b['modo'],seg=b['seg'],umbral_propio_ms=b['umbral_ms'],tirones_propios=b['tirones'],
                        umbral_comun_ms=cutoff,tirones_comunes=alt['tirones'],
                        tirones_comunes_min=alt['tirones_min'],duracion_comun_ms=alt['duracion_ms']))
            for label,subset in [
                    ('total',matched),
                    ('afectado',[r for r in matched if (num(r.get('ms_en_tiron')) or 0)>0]),
                    ('sin_tiron',[r for r in matched if num(r.get('ms_en_tiron'))==0]),
                    ('con_inicio',[r for r in matched if (num(r.get('tirones')) or 0)>0]),
                    ('sin_inicio',[r for r in matched if num(r.get('tirones'))==0])]:
                if not subset:continue
                stats=dict(escenario=scene,fuente=source,grupo=label,seg=len(subset))
                for k in ('max_ms','fps','ram_pct','libre_MiB','margen_MiB','compresion_res_MiB',
                          'juego_priv_MiB','juego_res_MiB','juego_shared_MiB','pag_entrada_s','pag_salida_s',
                          'lecturas_pag_s','disco_cola','disco_ms_op','disco_lectura_Bs','cpu_pct','gpu_pct','gpu_C','gpu_MHz','vram_MiB'):
                    vals=metrics(subset,k)
                    if vals:
                        for fn in (min,median,max):
                            stats[k+'_'+fn.__name__]=fn(vals)
                temporal.append(stats)
            for mode in dict.fromkeys(b['modo'] for b in group):
                rows=[b for b in group if b['modo']==mode]
                sensors=[r for r in matched if r['modo']==mode]
                row=dict(escenario=scene,fuente=source,modo=mode,pasadas=len(rows),seg=sum(metrics(rows,'seg')))
                for k in ('fps','low1','low01','media_ms','p95_ms','p99_ms','p999_ms','sd_ms','tirones_min','doble_refresco_pct','ms_gpu'):
                    row[k]=avg(metrics(rows,k))
                for k in ('tirones','n','descartados','generados','duracion_ms'):
                    vs=metrics(rows,k)
                    row[k]=sum(vs) if len(vs)==len(rows) else None
                row['min_fps']=min(metrics(rows,'min_fps'),default=None)
                row['max_fps']=max(metrics(rows,'max_fps'),default=None)
                for k in ('cpu_pct','gpu_pct','ram_pct','libre_MiB','commit_B_GiB','limite_B_GiB','compresion_res_MiB',
                          'juego_priv_MiB','juego_res_MiB','juego_shared_MiB','vram_MiB','pag_entrada_s','lecturas_pag_s',
                          'colector_cpu_pct','colector_ws_MiB','pm_cpu_pct','pm_ws_MiB','pulso_cpu_pct','pulso_ws_MiB'):
                    row[k]=avg(metrics(sensors,k))
                out.append(row)
            evidence.extend(dict(escenario=scene,fuente=source,**r) for r in evaluate(matched,group))
        for e in spikes:
            for r in ss:
                offset=int(r['seg'])-1-int(float(e['inicio_s']))
                if key(r)==key(e) and -2<=offset<=2+int(float(e['inicio_s'])+float(e['duracion_ms'])/1000)-int(float(e['inicio_s'])):
                    around.append({**r,'offset_s':offset,'evento_inicio_s':e['inicio_s'],'evento_ms':e['duracion_ms']})
        panels=[
            ('Duración visible · ms' if all(b['fuente']=='pantalla' for b in bs) else 'Tiempo disponible · ms',
             [('mediana_ms','#4ad6c5','Mediana'),('max_ms','#ffc969','Máximo')]),
            ('FPS por segundo',[('fps','#55c6ff','Cuadros por segundo')]),
            ('Utilización · %',[('cpu_pct','#a9a6ff','CPU'),('gpu_pct','#5ed9ca','GPU')]),
            ('RAM · MiB',[('libre_MiB','#55c6ff','Disponible'),('margen_MiB','#f6b768','Margen compromiso')]),
            ('Memoria · GiB',[('commit_B_GiB','#f6b768','Comprometida'),('limite_B_GiB','#e8e8f2','Límite')]),
            ('Páginas entrantes/s',[('pag_entrada_s','#62d6c4','Sistema')]),
            ('Lecturas por fallos/s',[('lecturas_pag_s','#e9a7f7','Sistema')]),
            ('Disco · ms por operación',[('disco_ms_op','#f6b768','Sistema')])]
        chart(dest/f'{scene}.svg',f'PULSO    /    Escenario {scene}    ·    {bs[0]["seg"]} s por tramo',
              bs,ss,spikes,[p for p in panels if any(metrics(ss,k) for k,_,_ in p[1])])
    write(dest/'comparacion.csv',out)
    write(dest/'reglas.csv',evidence)
    write(dest/'alrededor.csv',around)
    write(dest/'temporal.csv',temporal)
    write(dest/'sensibilidad.csv',sensitivity)
    write(dest/'contrastes.csv',list(paired([r for r in seconds if r['valido']=='1'])))

if __name__=='__main__':aggregate(BASE/'analisis')
