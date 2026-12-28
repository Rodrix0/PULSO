"""Escenario de lectura local. El navegador solicita exclusivamente contenido del banco."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from time import monotonic, sleep
import json, os, secrets, subprocess, threading
import ventanas as win
from ventanas import require

BASE=Path(__file__).resolve().parent
ROOT=BASE.parent.parent
TOOLS=ROOT/'.tools'/'cotidiano'
def page(i):
    topic=['Diseño','Tecnología','Naturaleza','Cultura'][i%4]
    body=''.join(f'<article><b>{topic} · Nota {j+1}</b><p>Una selección de lecturas locales para la prueba {i+1}. La lista se filtra y se desplaza antes de mostrar la página siguiente.</p></article>' for j in range(100))
    return ('<!doctype html><html lang="es"><meta charset="utf-8"><style>body{font:15px Segoe UI;margin:0;color:#173545}article{padding:12px 24px;border-bottom:1px solid #cadbd8}article:nth-child(odd){background:#f0f6f5}p{margin:6px 0}</style>'+body+'</html>').encode()
def environment(directory):
    variables=dict(os.environ)
    for key in ['LOCALAPPDATA','APPDATA','TMP','TEMP']:
        path=directory/key
        path.mkdir(parents=True,exist_ok=True)
        variables[key]=str(path)
    return variables

class Browser:
    def __init__(self,directory):
        self.directory=directory
        self.pending=None
        self.done=None
        self.state={}
        self.text="Comprobando el escritorio…"
        self.error=None
        self.stop=False
        self.t=0
        self.t0=None
        self.proc=None
        self.h=None
        self.key='/'+secrets.token_hex(20)+'/'
        self.video=(TOOLS/'video.mp4').read_bytes()
        self.articles=[page(i) for i in range(12)]
        self.index=(BASE/'inicio.html').read_bytes()
        self.server=ThreadingHTTPServer(('127.0.0.1',0),Handler)
        self.server.bench=self
        self.addr='127.0.0.1:'+str(self.server.server_port)
        threading.Thread(target=self.server.serve_forever,daemon=True).start()
    def start(self):
        chrome=Path(os.environ['ProgramFiles'])/'Google/Chrome/Application/chrome.exe'
        self.proc=subprocess.Popen([str(chrome),'--user-data-dir='+str(self.directory/'chrome'),
            '--no-first-run','--no-default-browser-check','--disable-sync','--disable-background-mode',
            '--autoplay-policy=no-user-gesture-required','--window-size=1050,680','--app=http://'+self.addr+self.key],
            env=environment(self.directory/'web'),stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        for _ in range(400):
            sleep(.1)
            if not self.h:
                h=win.find('Chrome_WidgetWin_1','PULSO · Lectura y video local')
                if win.pid(h)==self.proc.pid:self.h=h
            if _ in [50,190]:print('Inicio navegador',self.state,'ventana',bool(self.h),'foco',win.pid(win.active())==self.proc.pid,flush=True)
            if self.error: raise RuntimeError(self.error)
            if self.state.get('playing') and self.state['frames']>5 and self.state.get('focus'):
                h=win.active()
                if win.pid(h)==self.proc.pid:
                    self.h=h
                    return
        raise RuntimeError(f'Chrome sin ventana activa de prueba · {self.state} · salida {self.proc.poll()}')
    def top(self):
        require(self.proc.poll() is None and win.pid(self.h)==self.proc.pid,"Ventana de prueba cerrada")
        if win.active()!=self.h: win.foreground(self.h)
        for _ in range(35):
            sleep(.1)
            if win.active()==self.h and self.state.get('focus') and monotonic()-self.t<.7:return
        raise RuntimeError(f"Lectura sin foco · ventana {win.active()==self.h} · {self.state}")
    def check(self):
        require(self.proc.poll() is None and win.active()==self.h and not self.error,"Foco de lectura perdido o prueba cancelada")
    def go(self,identifier,seconds):
        self.done=None
        self.t0=None
        self.pending=dict(id=identifier,seconds=seconds)
        while self.t0 is None:
            self.check()
            require(monotonic()-self.t<3,"El navegador no responde")
            sleep(.008)
        return self.t0
    def close(self):
        self.stop=True
        if self.proc and self.h and self.proc.poll() is None and win.pid(self.h)==self.proc.pid:
            win.post(self.h,16,0,0)
            for _ in range(50):
                if not win.pid(self.h):break
                sleep(.1)
        self.server.shutdown()
        self.server.server_close()
        if self.proc:
            require(self.proc.wait(timeout=12)==0,'Chrome no terminó correctamente')

class Handler(BaseHTTPRequestHandler):
    def log_message(self,*a):pass
    def respond(self,mime,data):
        self.send_response(200)
        self.send_header('Content-Type',mime)
        self.send_header('Cache-Control','no-store')
        self.send_header('Content-Length',str(len(data)))
        self.end_headers()
        self.wfile.write(data)
    def do_GET(self):
        b=self.server.bench
        if self.headers.get('Host')!=b.addr:return self.send_error(403)
        if self.path==b.key:return self.respond('text/html; charset=utf-8',b.index)
        if self.path==b.key+'video':return self.respond('video/mp4',b.video)
        if self.path.startswith(b.key+'articulo?n='):
            return self.respond('text/html; charset=utf-8',b.articles[int(self.path.split('=')[-1])%12])
        self.send_error(404)
    def do_POST(self):
        b=self.server.bench
        size=int(self.headers.get('Content-Length',0))
        if self.path!=b.key+'data' or self.headers.get('Host')!=b.addr or self.headers.get('Origin')!='http://'+b.addr or size>250000:
            return self.send_error(403)
        body=json.loads(self.rfile.read(size))
        reply={}
        if body['type']=='stage':
            b.state=body
        elif body['type']=='ready':
            b.state=body
            b.t=monotonic()
            reply.update(text=b.text,stop=b.stop)
            if b.pending:
                reply.update(b.pending)
                b.pending=None
                b.t0=monotonic()
        elif body['type']=='results':b.done=body
        elif body['type']=='error':b.error=body['error']
        self.respond('application/json',json.dumps(reply).encode())
if __name__=="__main__":
    b=Browser(TOOLS/secrets.token_hex(6))
    try:
        b.start()
        start=b.go('corto',6)
        while not b.done and monotonic()-start<10:sleep(.1)
        print(b.done['before'],b.done['after'],b.done['ms'],b.done['lost'],b.done['rows'][:3])
    finally:b.close()
