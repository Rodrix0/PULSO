"""Integridad del informe del 28/12/2026. No contiene reglas del motor."""
from collections import Counter
import math
import re
import xml.etree.ElementTree as ET
from procesar import BASE,ROOT,read

def check(condition,msg):
    if not condition:raise ValueError(msg)

def main():
    d=BASE/'analisis'
    blocks=list(read(d/'bloques.csv'))
    check(len(blocks)==21,'Cantidad de bloques')
    reference={}
    for r in read(BASE.parent/'Fase3_1/visibles.csv'):
        reference.setdefault(r['bloque'],[]).append(float(r['ms']))
    by_scene=Counter()
    for b in blocks:
        trace=list(read(d/'intervalos'/f"{b['serie']}-{b['bloque']}.csv"))
        times=[float(r['ms']) for r in trace]
        check(b['valido']=='1' and b['fuente']=='pantalla','Fuente o exclusión')
        check(len(trace)==int(b['n']) and math.isclose(len(trace)/int(b['seg']),float(b['fps'])),'FPS')
        check(math.isclose(sum(times)/len(times),float(b['media_ms'])),'Media')
        if b['escenario']=='A':check(reference[b['bloque']]==times,'Diferencia con 3.1')
        by_scene[b['escenario']]+=len(trace)
    check(by_scene==dict(A=39387,B=4881,Mixto=10691,**{'C-mixto':2434}),'Escenas')
    for scene in by_scene:
        ET.parse(d/f'{scene}.svg')
    data=list(read(d/'segundos.csv'))
    check(len(data)==855 and sum(int(r['fps']) for r in data)==sum(by_scene.values()),'Ventanas temporales')
    check(len(list(read(d/'tirones.csv')))==73,'Episodios')
    check(len(list(read(d/'reglas.csv')))==40,'Diagnósticos')
    for path in re.findall(r'\]\(([^)]+)\)',(ROOT/'FASE3_2.md').read_text(encoding='utf8')):
        if not path.startswith('https://'):check((ROOT/path).is_file(),path)
    print('Análisis verificado',dict(by_scene),len(data),'segundos')

if __name__=='__main__':main()
