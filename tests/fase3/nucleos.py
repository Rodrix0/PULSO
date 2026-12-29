"""Topología de procesadores físicos según las máscaras de Windows x64."""
import ctypes as c
from ctypes import wintypes as w
from sensores import OUT,save

def topology():
    kernel=c.WinDLL('kernel32',use_last_error=True)
    get=kernel.GetLogicalProcessorInformationEx
    get.argtypes=[w.DWORD,c.c_void_p,c.POINTER(w.DWORD)]
    get.restype=w.BOOL
    n=w.DWORD()
    get(0,None,c.byref(n))
    buf=c.create_string_buffer(n.value)
    if not get(0,buf,c.byref(n)):raise c.WinError(c.get_last_error())
    rows=[]
    off=0
    while off<n.value:
        rel=w.DWORD.from_buffer(buf,off).value
        size=w.DWORD.from_buffer(buf,off+4).value
        assert rel==0 and size>=48
        groups=w.WORD.from_buffer(buf,off+30).value
        assert groups==1 and w.WORD.from_buffer(buf,off+40).value==0
        mask=c.c_uint64.from_buffer(buf,off+32).value
        logical=[i for i in range(64) if mask&(1<<i)]
        assert len(logical)==2
        rows.append(dict(nucleo=len(rows),logico_a=logical[0],logico_b=logical[1]))
        off+=size
    assert len(rows)==8
    return rows
if __name__=='__main__':
    rows=topology()
    print(rows)
    save(OUT/'topologia.csv',rows)
