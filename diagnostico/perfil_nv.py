"""Consulta opcional de solo lectura mediante NVAPI DRS. No importa el registro de juegos."""
import sys,ctypes as c,csv
from pathlib import Path
P,U=c.c_void_p,c.c_uint32
def query(exe):
    lib=c.WinDLL('nvapi64.dll',winmode=0x800)
    get=lib.nvapi_QueryInterface
    get.restype=P
    get.argtypes=[U]
    def fn(code,*types):
        addr=get(code)
        if not addr:raise OSError('Interfaz NVAPI no disponible')
        return c.CFUNCTYPE(c.c_int,*types)(addr)
    def check(s):
        if s:raise OSError(f'NVAPI {s}')
    check(fn(0x0150e828)())
    session=P()
    check(fn(0x0694d52e,P)(c.byref(session)))
    try:
        check(fn(0x375dbd6b,P)(session))
        for name in ['base','global','aplicacion']:
            profile=P()
            if name!='aplicacion':
                code=fn(0xda8466a0 if name=='base' else 0x617bff9f,P,P)(session,c.byref(profile))
            else:
                app=(U*(2+3*1024))()
                app[0]=c.sizeof(app)|(1<<16)
                appname=c.create_unicode_buffer(exe,2048)
                code=fn(0xeee566b2,P,P,P,P)(session,appname,c.byref(profile),app)
            for k,id in [('FRL_FPS',0x10835002),('VSYNCMODE',0x00a879cf)]:
                value=location=None
                status=code
                if not status:
                    # NVDRS_SETTING_V1 con miembros de 4096 bytes y dos uniones.
                    for union in (1025,1026):
                        buf=(U*(1030+2*union))()
                        buf[0]=c.sizeof(buf)|(1<<16)
                        status=fn(0x73bf8338,P,P,U,P)(session,profile,id,buf)
                        if status!=-9:break
                    if not status and buf[1025]==id and buf[1026]==0:
                        value=hex(buf[1030+union])
                        location=buf[1027]
                yield dict(perfil=name,opcion=k,consulta_perfil=code,estado=status,valor=value,ubicacion=location)
    finally:
        fn(0xdad9cff8,P)(session)
if __name__=='__main__':
    rows=list(query(sys.argv[1]))
    root=Path(__file__).resolve().parents[1]/'mediciones/Fase3_2'
    root.mkdir(parents=True,exist_ok=True)
    with (root/'nvidia_perfil.csv').open('w',newline='') as f:
        w=csv.DictWriter(f,rows[0]);w.writeheader();w.writerows(rows)
    print(rows)
