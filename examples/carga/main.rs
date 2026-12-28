//! Banco optativo en Windows. Compila el motor de PULSO sin la configuración del usuario.
#![cfg(not(test))]
#![allow(dead_code)]
#[path = "../../src/energy.rs"]
mod energy;
#[path = "../../src/engine.rs"]
mod engine;
#[path = "../../src/monitor.rs"]
mod monitor;
#[path = "../../src/policy.rs"]
mod policy;
#[path = "../../src/profile.rs"]
mod profile;
mod regulator {
    include!("../../src/regulator.rs");
}
mod serie;
#[path = "../../src/store.rs"]
mod store;
mod ventana;

use engine::Engine;
use monitor::Owned;
use profile::{Preference, Profile};
use std::{
    env,
    fs::{self, File},
    io::{BufRead, BufReader, Write},
    os::windows::process::CommandExt,
    path::Path,
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicU32, Ordering},
    time::{Duration, Instant},
};
use ventana::Window;
use windows::Win32::{
    Foundation::*,
    System::{Power::*, Threading::*},
    UI::{Accessibility::*, WindowsAndMessaging::*},
};

struct Worker {
    window: Window,
    process: Child,
    query: Owned,
}
impl Worker {
    fn new(folder: &Path, role: u32, probe: &Window, store: &mut store::Store) -> Self {
        Self::start(folder, role, probe, store, 3, 0)
    }
    fn start(
        folder: &Path,
        role: u32,
        probe: &Window,
        store: &mut store::Store,
        threads: usize,
        mib: usize,
    ) -> Self {
        let exe = folder.join(format!("fondo-{role}.exe"));
        fs::copy(env::current_exe().unwrap(), &exe).unwrap();
        let mut p = Command::new(&exe)
            .arg("worker")
            .arg(role.to_string())
            .arg((probe.h.0 as usize).to_string())
            .arg(probe.pid.to_string())
            .arg(threads.to_string())
            .arg(mib.to_string())
            .creation_flags(0x08000000)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let pid = p.id();
        let mut line = String::new();
        BufReader::new(p.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let w = Window {
            pid,
            h: HWND(line.trim().parse::<usize>().unwrap() as *mut _),
        };
        assert!(w.valid());
        let q =
            Owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.unwrap());
        let path = monitor::image(q.0).unwrap();
        assert_eq!(Path::new(&path), exe);
        assert!(regulator::candidate(&path) && energy::automatic(q.0));
        store.toggle(&path).unwrap();
        store.toggle_eco(&path).unwrap();
        Self {
            window: w,
            process: p,
            query: q,
        }
    }
    fn cpu(&self) -> f64 {
        monitor::times(self.query.0).unwrap().1 as f64 / 1e7
    }
    fn check(&self, eco: bool) {
        assert_eq!(energy::applied(self.query.0), Some(eco));
        if !eco {
            assert!(energy::automatic(self.query.0));
        }
    }
}
impl Drop for Worker {
    fn drop(&mut self) {
        if self.window.valid() {
            unsafe {
                let _ = PostMessageW(Some(self.window.h), WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        for _ in 0..40 {
            if self.process.try_wait().ok().flatten().is_some() {
                break;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }
}

static EVENT: AtomicU32 = AtomicU32::new(0);
unsafe extern "system" fn focused(
    _: HWINEVENTHOOK,
    _: u32,
    w: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    EVENT.store(monitor::pid_of(w), Ordering::Relaxed);
}
fn pump(engine: &mut Engine) -> u32 {
    unsafe {
        let mut m = MSG::default();
        while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&m);
        }
    }
    let pid = EVENT.swap(0, Ordering::Relaxed);
    if pid != 0 {
        engine.focus(pid);
    }
    pid
}
fn delay(t: Instant) {
    std::thread::sleep(t.saturating_duration_since(Instant::now()));
}
fn check_power() -> u8 {
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.unwrap();
    assert!(
        energy::Source::read() == energy::Source::Battery
            && (21..=100).contains(&s.BatteryLifePercent),
        "Se necesita batería con más de 20 %"
    );
    s.BatteryLifePercent
}
fn check(e: &Engine, w: &[Worker], probe: &Window) {
    assert!(probe.valid() && w.iter().all(|a| a.window.valid()));
    assert_eq!(
        monitor::foreground(),
        probe.pid,
        "Cambió el foco durante la prueba"
    );
    assert!(!e.fault() && e.reg.count() == 0 && e.monitor.ram < 80. && e.monitor.total > 0.);
    check_power();
}
fn cpu_time() -> f64 {
    monitor::times(unsafe { GetCurrentProcess() }).unwrap().1 as f64 / 1e7
}

struct Session(HWINEVENTHOOK);
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.0);
            SetThreadExecutionState(ES_CONTINUOUS);
        }
    }
}

fn main() {
    let args: Vec<_> = env::args().collect();
    if args.get(1).is_some_and(|s| s == "worker") {
        ventana::child(
            args[2].parse().unwrap(),
            args[3].parse().unwrap(),
            args[4].parse().unwrap(),
            args[5].parse().unwrap(),
            args.get(6).map_or(0, |x| x.parse().unwrap()),
        );
        return;
    }
    if args.get(1).map(String::as_str) == Some("--serie") {
        serie::run(&args[2..]);
        return;
    }
    if args.get(1).map(String::as_str) != Some("--medir") {
        println!(
            "Uso: cargo run --release --locked --example carga -- --medir [primer bloque] [último bloque]"
        );
        return;
    }
    let first_block: usize = args.get(2).map_or(1, |x| x.parse().unwrap());
    let last_block: usize = args.get(3).map_or(32, |x| x.parse().unwrap());
    assert!(1 <= first_block && first_block <= last_block && last_block <= 32);
    println!("Batería inicial {} %", check_power());
    let cores = unsafe { GetActiveProcessorCount(0xffff) };
    assert!(
        cores >= 12,
        "Esta carga requiere al menos 12 procesadores lógicos"
    );
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let root = env::current_dir().unwrap();
    let profile = root.join(".tools").join(format!("carga-{stamp}"));
    let dir = root.join("mediciones").join(format!("Carga-{stamp}"));
    fs::create_dir_all(root.join("mediciones")).unwrap();
    fs::create_dir_all(root.join(".tools")).unwrap();
    fs::create_dir(&dir).unwrap();
    fs::create_dir(&profile).unwrap();
    println!("Carpeta: {}. CPU lógicas: {cores}", dir.display());
    let mut store = store::Store::load(profile.clone()).unwrap();
    let probe = Window {
        h: HWND(ventana::spawn(0, 0) as *mut _),
        pid: std::process::id(),
    };
    let mut out = File::create(dir.join("bloques.csv")).unwrap();
    let mut lat = File::create(dir.join("latencias.csv")).unwrap();
    let mut samples = File::create(dir.join("motor.csv")).unwrap();
    writeln!(out,"bloque,perfil,modo,espera_s,duracion_s,trabajo_A,trabajo_B,CPU_fondo_pct,CPU_coordinador_s,CPU_sistema_pct,RAM_sistema_pct,foco_ms,restauracion_ms,primera_respuesta_ms,fin_a_fin_ms,objetivo_A,objetivo_B,bateria_pct").unwrap();
    writeln!(lat, "bloque,perfil,modo,peticion,principal_ms,fondo_ms").unwrap();
    writeln!(samples,"bloque,perfil,modo,segundos,CPU_sistema_pct,RAM_sistema_pct,CPU_A_pct,CPU_B_pct,decisiones,eco_A,eco_B").unwrap();
    let hook = unsafe {
        SetWinEventHook(
            EVENT_SYSTEM_FOREGROUND,
            EVENT_SYSTEM_FOREGROUND,
            None,
            Some(focused),
            0,
            0,
            WINEVENT_OUTOFCONTEXT,
        )
    };
    assert!(!hook.is_invalid());
    let _session = Session(hook);
    unsafe {
        SetThreadExecutionState(ES_CONTINUOUS | ES_SYSTEM_REQUIRED);
    }
    let start = Instant::now();
    while monitor::foreground() != probe.pid {
        if start.elapsed().as_secs() == 2 {
            println!("Esperando foco de PULSO · Prueba de respuesta");
        }
        assert!(
            probe.valid() && start.elapsed().as_secs() < 90,
            "No se obtuvo el foco de la ventana de referencia"
        );
        std::thread::sleep(Duration::from_secs(1));
    }
    let workers = [
        Worker::new(&profile, 1, &probe, &mut store),
        Worker::new(&profile, 2, &probe, &mut store),
    ];
    let mut e = Engine::new(store).unwrap();
    println!("Dos procesos propios con tres hilos de cálculo cada uno. Comienza la serie.");
    e.configure(
        &monitor::image(workers[0].query.0).unwrap(),
        Preference::Protect,
    )
    .unwrap();
    e.configure(
        &monitor::image(workers[1].query.0).unwrap(),
        Preference::Early,
    )
    .unwrap();
    // Cada perfil ocupa cada posición una vez. Invertir dos de los cuatro pares.
    let order = [[0, 1, 3, 2], [1, 2, 0, 3], [2, 3, 1, 0], [3, 0, 2, 1]];
    for block in first_block..=last_block {
        let round = (block - 1) / 8;
        let pi = order[round][((block - 1) % 8) / 2];
        let policy = Profile::ALL[pi];
        let real = block.is_multiple_of(2) ^ [false, true, true, false][round] ^ (pi % 2 == 1);
        let label = policy.label();
        let expected = match policy {
            Profile::Balanced | Profile::Custom => 1,
            Profile::Saving => 2,
            Profile::Performance => 0,
        };
        let mode = if real { "Real" } else { "Simulacion" };
        e.select_profile(policy).unwrap();
        assert!(!e.live);
        e.live = real;
        let a = &workers[0];
        let b = &workers[1];
        for p in &workers {
            p.check(false);
        }
        let t0 = Instant::now();
        let mut next = t0;
        let mut sum_cpu = 0.;
        let mut sum_ram = 0.;
        let mut n = 0;
        let mut targets = None;
        let mut tick = |e: &mut Engine, measured: bool| {
            pump(e);
            e.sample(false);
            check(e, &workers, &probe);
            let row_cpu = |p: &Worker| {
                e.monitor
                    .rows
                    .iter()
                    .find(|r| r.id.pid == p.window.pid)
                    .unwrap()
                    .cpu
                    .unwrap_or_default()
            };
            let cpu = e.monitor.cpu.unwrap_or_default();
            let qa = energy::applied(a.query.0).unwrap();
            let qb = energy::applied(b.query.0).unwrap();
            let active = [e.eco.holds(a.window.pid), e.eco.holds(b.window.pid)];
            assert!(e.eco.count() <= expected);
            assert_eq!([qa, qb], active.map(|v| real && v));
            if e.eco.count() == expected {
                if policy == Profile::Custom {
                    assert_eq!(active, [false, true]);
                }
                assert_eq!(*targets.get_or_insert(active), active);
            }
            writeln!(
                samples,
                "{block},{label},{mode},{:.4},{cpu:.4},{:.4},{:.4},{:.4},{},{qa},{qb}",
                t0.elapsed().as_secs_f64(),
                e.monitor.ram,
                row_cpu(a),
                row_cpu(b),
                e.eco.count()
            )
            .unwrap();
            if measured {
                sum_cpu += cpu;
                sum_ram += e.monitor.ram;
                n += 1;
                assert_eq!(e.eco.count(), expected);
                for (p, selected) in workers.iter().zip(active) {
                    p.check(real && selected);
                }
            }
        };
        loop {
            delay(next);
            tick(&mut e, false);
            if e.eco.count() == expected && t0.elapsed().as_secs() >= 5 {
                break;
            }
            assert!(
                t0.elapsed().as_secs() < 55,
                "EcoQoS no alcanzó las decisiones requeridas"
            );
            next += Duration::from_millis(2500);
        }
        let active_a = e.eco.holds(a.window.pid);
        let active_b = e.eco.holds(b.window.pid);
        a.check(real && active_a);
        b.check(real && active_b);
        assert_eq!(
            e.store.pending("eco-pendientes.txt").unwrap().len(),
            if real { expected } else { 0 }
        );
        let wait = t0.elapsed().as_secs_f64();
        println!(
            "Bloque {block} {label} {mode} · {expected} decisiones tras {wait:.2} s. Objetivos A {active_a} B {active_b}"
        );
        // Dejar que se estabilice la política antes de comparar el mismo trabajo.
        std::thread::sleep(Duration::from_millis(2500));
        tick(&mut e, false);
        let base = [a.window.count(), b.window.count()];
        let cpu0 = a.cpu() + b.cpu();
        let host = cpu_time();
        let t = Instant::now();
        let mut data = Vec::with_capacity(200);
        for i in 0..200 {
            delay(t + Duration::from_millis(i as u64 * 100));
            pump(&mut e);
            assert_eq!(monitor::foreground(), probe.pid);
            if i > 0 && i % 25 == 0 {
                tick(&mut e, true);
            }
            let fg = probe.measure(i);
            let bg = a.window.measure(i);
            data.push((fg, bg));
        }
        delay(t + Duration::from_secs(20));
        let elapsed = t.elapsed().as_secs_f64();
        let work = [a.window.count() - base[0], b.window.count() - base[1]];
        let cpu = (a.cpu() + b.cpu() - cpu0) * 100. / cores as f64 / elapsed;
        let parent_cpu = cpu_time() - host;
        tick(&mut e, true);
        assert_eq!(n, 8);
        assert!(elapsed < 20.3 && work.iter().all(|v| *v > 0));
        for (i, (fg, bg)) in data.iter().enumerate() {
            writeln!(lat, "{block},{label},{mode},{i},{fg:.6},{bg:.6}").unwrap();
        }
        // La activación real entrega EVENT_SYSTEM_FOREGROUND al mismo método Engine::focus.
        let f = Instant::now();
        assert!(
            unsafe { SetForegroundWindow(a.window.h) }.as_bool(),
            "Windows no permitió activar la auxiliar"
        );
        while monitor::foreground() != a.window.pid {
            assert!(f.elapsed() < Duration::from_secs(2));
            std::thread::yield_now();
        }
        let foreground = f.elapsed().as_secs_f64() * 1000.;
        while pump(&mut e) != a.window.pid {
            assert!(
                f.elapsed() < Duration::from_secs(2),
                "No llegó el evento de foco"
            );
            std::thread::yield_now();
        }
        assert!(!e.eco.holds(a.window.pid));
        assert_eq!(e.eco.holds(b.window.pid), active_b);
        a.check(false);
        b.check(real && active_b);
        let restored = f.elapsed().as_secs_f64() * 1000.;
        let first = a.window.measure(0);
        let end = f.elapsed().as_secs_f64() * 1000.;
        assert_eq!(monitor::foreground(), a.window.pid);
        assert!(e.reset());
        for p in &workers {
            p.check(false);
        }
        assert!(e.store.pending("eco-pendientes.txt").unwrap().is_empty());
        assert!(e.store.pending("pendientes.txt").unwrap().is_empty());
        let pct = check_power();
        writeln!(out,"{block},{label},{mode},{wait:.4},{elapsed:.6},{},{},{cpu:.5},{parent_cpu:.6},{:.5},{:.5},{foreground:.6},{restored:.6},{first:.6},{end:.6},{active_a},{active_b},{pct}",work[0],work[1],sum_cpu/n as f64,sum_ram/n as f64).unwrap();
        out.flush().unwrap();
        lat.flush().unwrap();
        samples.flush().unwrap();
        println!(
            "Bloque {block} completo · {} mosaicos · vuelta y primera respuesta {end:.2} ms. Ambas políticas restauradas. Batería {pct} %.",
            work[0] + work[1]
        );
        a.window.back();
        std::thread::sleep(Duration::from_millis(400));
        assert_eq!(monitor::foreground(), probe.pid);
    }
    drop(e);
    drop(workers);
    println!("Serie finalizada. Diarios vacíos.");
}
