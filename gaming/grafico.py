"""Figura del episodio más largo a partir de muestras por segundo."""
from html import escape
from math import log1p
from memoria import OUT, read

def plot():
    rows=list(read(OUT/'congelamiento.csv'))
    n=len(rows)
    x0,step=198,69
    lines=[f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {x0+n*step+20} 618" width="{x0+n*step+20}" height="618">',
        '<rect width="100%" height="100%" fill="#111f2e"/>',
        '<style>text{font:13px Segoe UI,sans-serif;fill:#d4e5ef}.heading{font-size:20px;font-weight:700}.muted{fill:#a1bcce}</style>']
    def text(x,y,t,cls='',anchor='start'):
        lines.append(f'<text x="{x}" y="{y}" class="{cls}" text-anchor="{anchor}">{escape(str(t))}</text>')
    text(20,31,'PULSO   /   C-mixto   ·   Bloque 2   ·   Congelamiento de 3,06 segundos','heading')
    text(20,56,'La banda marca los segundos alcanzados por el episodio completo de 3,56 s. Hay otros tirones después.','muted')
    text(20,96,'Segundo del bloque')
    for i,row in enumerate(rows):
        x=x0+i*step
        if row['fase']=='durante':
            lines.append(f'<rect x="{x}" y="71" width="{step}" height="500" fill="#643546" opacity="0.64"/>')
        text(x+step/2,96,row['seg'],anchor='middle')
    for j,(label,key,color,log) in enumerate([
        ('Inicios visibles','fps','#56cec0',False),('RAM libre · MiB','libre_MiB','#7cbbff',False),
        ('Margen · MiB','margen_MiB','#ffcc77',False),('Lecturas por fallos/s','lecturas_pag_s','#e6aaed',True),
        ('Cola del disco','disco_cola','#ff9279',True),('GPU · %','gpu_pct','#56cec0',False)]):
        y=178+j*78
        text(20,y-26,label)
        values=[float(r[key]) for r in rows]
        scale=log1p if log else lambda v:v
        maximum=scale(max(values)) or 1
        for i,val in enumerate(values):
            h=42*scale(val)/maximum
            x=x0+i*step
            lines.append(f'<rect x="{x+12}" y="{y-h}" width="{step-24}" height="{h}" fill="{color}"/>')
            text(x+step/2,y-51,f'{val:.2f}' if key=='disco_cola' else f'{val:.0f}',anchor='middle')
    text(20,600,'Cada fila tiene escala propia. Lecturas y cola usan log(1 + valor). El margen es el límite menos la memoria comprometida.','muted')
    (OUT/'congelamiento.svg').write_text(chr(10).join(lines+['</svg>']),encoding='utf8')

if __name__=='__main__':plot()
