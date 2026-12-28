"""Verifica la RC con un perfil aislado. Nunca inicia suspensión ni reinicio."""
import ctypes as c
from datetime import datetime
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys
import time
import uuid

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tests/cotidiano"))
import ventanas as win
from ventanas import require

APP = ROOT / "target/release/pulso.exe"
BASE = ROOT / ".tools"
OUT = ROOT / "mediciones/Recuperacion-rc1"
TICK = win.api(win.K, "GetTickCount64", win.quad)
OPEN = win.api(win.K, "OpenProcess", win.ptr, win.dword, win.sint, win.dword)
CLOSE = win.api(win.K, "CloseHandle", win.sint, win.ptr)
IMAGE = win.api(win.K, "QueryFullProcessImageNameW", win.sint, win.ptr, win.dword, win.ptr, win.ptr)


def plugged():
    status = win.Energy()
    require(win.sys_power(c.byref(status)) and status.ac == 1, "Se requiere corriente externa")


def report(stage, **info):
    event = dict(etapa=stage, hora=datetime.now().astimezone().isoformat(), **info)
    line = json.dumps(event, ensure_ascii=False)
    with (OUT/"resultados.jsonl").open("a", encoding="utf8") as log:
        log.write(line+"\n")
    print(line, flush=True)


def verify(profile, pid):
    plugged()
    h = win.find("PulsoDesktopPhase1", "PULSO")
    require(h and win.pid(h) == pid and not win.visible(h), "Instancia de bandeja incorrecta")
    require(win.caption(win.get_item(h, 23)).startswith("Activar modo real"), "Sin simulación")
    require(win.message(win.get_item(h, 40), 395) > 0, "Inventario ausente")
    require((profile/"perfil.txt").read_text(encoding="utf8") == "Rendimiento", "Perfil")
    for name in ["pendientes.txt", "eco-pendientes.txt"]:
        f = profile/name
        require(not f.exists() or not f.stat().st_size, "Restauración pendiente")
    return h


def start(profile):
    plugged()
    require(not win.find("PulsoDesktopPhase1", "PULSO"), "Ya hay una instancia")
    proc = subprocess.Popen([str(APP), "--tray"], env=dict(os.environ, LOCALAPPDATA=str(profile.parent)))
    try:
        for _ in range(100):
            time.sleep(.1)
            require(proc.poll() is None, "Salida prematura")
            h = win.window(proc)
            if h and win.get_item(h, 40) and win.message(win.get_item(h, 40), 395):
                verify(profile, proc.pid)
                return proc
        raise RuntimeError("La bandeja no respondió")
    except BaseException:
        win.exit_app(proc)
        raise


def interrupted():
    # Un escritor del propio banco sale sin destruir sus objetos. Solo el auxiliar
    # de pruebas conserva prioridad reducida. La RC debe restaurarla al abrir.
    result = subprocess.check_output(["cargo","test","--release","--locked","--no-run",
                                      "--message-format=json"], cwd=ROOT, text=True, encoding="utf8")
    binaries = [r["executable"] for r in map(json.loads, result.splitlines())
                if r.get("executable") and r["target"]["kind"] == ["bin"]
                and r["target"]["name"] == "pulso" and r["profile"]["test"]]
    require(len(binaries) == 1, "Ejecutable de prueba ambiguo")
    test = Path(binaries[0]).resolve()
    require(test.is_relative_to(ROOT/"target"/"release"), "Ruta del auxiliar")
    folder = BASE/("escritor-"+uuid.uuid4().hex)
    folder.mkdir()
    writer = subprocess.Popen([str(test),"--ignored","--exact","regulator::desktop_tests::interrupted_writer"],
                              env=dict(os.environ, TMP=str(folder), TEMP=str(folder), PULSO_TEST_EXIT="1"))
    require(writer.wait(10) == 23, "El escritor no dejó el estado esperado")
    profile = folder/"PULSO-Alpha"
    (folder/f"pulso-exit-{writer.pid}").rename(profile)
    (profile/"perfil.txt").write_text("Rendimiento", encoding="utf8")
    pid, born, path = (profile/"pendientes.txt").read_text(encoding="utf8").strip().split("\t")
    require(Path(path) == test, "Ruta inesperada")
    handle = OPEN(0x1000, False, int(pid))
    require(handle, "Auxiliar ausente")
    proc = None
    try:
        buf, size = c.create_unicode_buffer(32768), win.dword(32768)
        require(IMAGE(handle,0,buf,c.byref(size)) and Path(buf.value) == test, "Identidad del auxiliar")
        a,b,k,u = (win.quad() for _ in range(4))
        require(win.process_times(handle,c.byref(a),c.byref(b),c.byref(k),c.byref(u))
                and a.value == int(born), "Creación distinta")
        class Child:
            _handle = handle
        require(win.policy(Child) == (4,(0,0)), "Estado inicial")
        proc = start(profile)
        require(win.policy(Child) == (5,(0,0)), "La RC no restauró la prioridad")
        h = verify(profile, proc.pid)
        for event in (4,18,7,6,10):
            require(win.message(h,536,event) == 1, "Mensaje de alimentación")
        require(win.message(h,17) == 1, "Consulta fin de sesión")
        win.message(h,22,0)
        win.message(h,278,1)
        verify(profile, proc.pid)
        require(win.policy(Child) == (5,(0,0)), "Prioridad residual")
        fixture = win.find("Static","PULSO prueba")
        require(fixture and win.pid(fixture)==int(pid), "Ventana auxiliar")
        win.post(fixture,16,0,0)
    finally:
        CLOSE(handle)
        win.exit_app(proc)
    report("aislada", prioridad=[4,5], eco=False, diarios_vacios=True, modo="simulación",
           perfil="Rendimiento", mensajes_locales=[4,18,7,6,10], cierre_cancelado=True)


def main(stage):
    OUT.mkdir(parents=True,exist_ok=True)
    plugged()
    if stage=="aislada":
        return interrupted()
    marker = OUT/"sesion.json"
    digest = hashlib.sha256(APP.read_bytes()).hexdigest()
    boot = time.time()-TICK()/1000
    if stage=="antes":
        key = uuid.uuid4().hex
        profile = BASE/("sesion-"+key)/"PULSO-Alpha"
        profile.mkdir(parents=True)
        (profile/"perfil.txt").write_text("Rendimiento", encoding="utf8")
        proc = start(profile)
        try:
            marker.write_text(json.dumps(dict(key=key, pid=proc.pid, sha256=digest, boot=boot,
                                              inicio=time.time())),encoding="utf8")
            report(stage, pid=proc.pid, sha256=digest, perfil="Rendimiento", permisos=0)
            # Esperar al cierre normal de la sesión. No hay inicio automático.
            proc.wait(timeout=1800)
        finally:
            win.exit_app(proc)
        return
    data = json.loads(marker.read_text(encoding="utf8"))
    key = uuid.UUID(hex=data["key"]).hex
    require(data["sha256"] == digest, "Binario distinto")
    profile = BASE/("sesion-"+key)/"PULSO-Alpha"
    require(profile.is_dir() and not (profile/"permitidas.txt").exists(), "Perfil inesperado")
    if stage=="comprobar":
        require(abs(boot-data["boot"]) < 60, "Sesión diferente")
        verify(profile, data["pid"])
        report(stage, pid=data["pid"], responde=True, simulacion=True, diarios_vacios=True)
    elif stage=="posterior":
        require(boot>data["inicio"], "El arranque sigue siendo el anterior")
        proc=start(profile)
        try:
            verify(profile,proc.pid)
            report(stage, nuevo_arranque=datetime.fromtimestamp(boot).isoformat(), perfil="Rendimiento",
                   simulacion=True, diarios_vacios=True, sha256=digest)
        finally:
            win.exit_app(proc)
    else:
        raise ValueError("Elegí aislada, antes, comprobar o posterior")


if __name__=="__main__":
    main(sys.argv[1])
