//! Comparación con un control sin motor. Solo opera sobre las dos rutas temporales.
use super::*;
use windows::{
    Win32::System::{Performance::*, SystemInformation::*},
    core::{PCWSTR, w},
};

struct Paging(PDH_HQUERY, PDH_HCOUNTER, Instant, f64);
impl Paging {
    fn new() -> Self {
        unsafe {
            let mut q = PDH_HQUERY::default();
            assert_eq!(PdhOpenQueryW(PCWSTR::null(), 0, &mut q), 0);
            let mut x = Self(q, PDH_HCOUNTER::default(), Instant::now(), 0.);
            assert_eq!(
                PdhAddEnglishCounterW(q, w!(r"\Memory\Pages Input/sec"), 0, &mut x.1),
                0
            );
            assert_eq!(PdhCollectQueryData(q), 0);
            x
        }
    }
    fn read(&mut self) -> f64 {
        if self.2.elapsed() >= Duration::from_secs(1) {
            let mut v = PDH_FMT_COUNTERVALUE::default();
            unsafe {
                assert_eq!(PdhCollectQueryData(self.0), 0);
                assert_eq!(
                    PdhGetFormattedCounterValue(self.1, PDH_FMT_DOUBLE, None, &mut v),
                    0
                );
                assert!(v.CStatus <= 1);
                self.3 = v.Anonymous.doubleValue;
            }
            self.2 = Instant::now();
        }
        self.3
    }
}
impl Drop for Paging {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}

struct Supply {
    ac: u8,
    pct: u8,
    saver: u8,
    discharge: Option<i32>,
}
fn supply() -> Supply {
    let mut p = SYSTEM_POWER_STATUS::default();
    let mut b = SYSTEM_BATTERY_STATE::default();
    unsafe { GetSystemPowerStatus(&mut p) }.unwrap();
    let ok = unsafe {
        CallNtPowerInformation(
            SystemBatteryState,
            None,
            0,
            Some((&mut b as *mut SYSTEM_BATTERY_STATE).cast()),
            size_of_val(&b) as u32,
        )
    }
    .is_ok();
    let rate = b.Rate as i32;
    let discharging = ok
        && p.ACLineStatus == 0
        && b.BatteryPresent
        && b.Discharging
        && !b.AcOnLine
        && !b.Charging
        && rate < -1;
    Supply {
        ac: p.ACLineStatus,
        pct: p.BatteryLifePercent,
        saver: p.SystemStatusFlag,
        discharge: if discharging {
            rate.checked_neg()
        } else {
            None
        },
    }
}
const MIB: u64 = 1048576;
fn status() -> MEMORYSTATUSEX {
    let mut mem = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    unsafe { GlobalMemoryStatusEx(&mut mem) }.unwrap();
    mem
}
fn used(m: &MEMORYSTATUSEX) -> f64 {
    100. * (1. - m.ullAvailPhys as f64 / m.ullTotalPhys as f64)
}
fn safe(mem: &MEMORYSTATUSEX, pages: f64) {
    assert!(
        mem.ullAvailPhys >= 1700 * MIB && used(mem) < 89.5 && mem.ullAvailPageFile > 4096 * MIB,
        "Reserva de memoria"
    );
    assert!(
        pages < 4096.,
        "Se interrumpe por lecturas de páginas ({pages:.0}/s)"
    );
}
fn chunk(index: usize) -> Vec<u8> {
    let mut v = Vec::new();
    v.try_reserve_exact(32 * 1024 * 1024).unwrap();
    v.resize(32 * 1024 * 1024, 0);
    for (i, p) in v.as_chunks_mut::<4096>().0.iter_mut().enumerate() {
        p[..8].copy_from_slice(&((i + 8192 * index) as u64).to_le_bytes());
    }
    v
}
fn priority(p: &Worker) -> MEMORY_PRIORITY {
    let mut v = MEMORY_PRIORITY_INFORMATION::default();
    unsafe {
        GetProcessInformation(
            p.query.0,
            ProcessMemoryPriority,
            (&mut v as *mut MEMORY_PRIORITY_INFORMATION).cast(),
            size_of_val(&v) as u32,
        )
    }
    .unwrap();
    v.MemoryPriority
}
fn confirm(w: &[Worker; 2], e: Option<&Engine>) {
    for p in w {
        let rules = e.filter(|e| e.live);
        p.check(rules.is_some_and(|e| e.eco.holds(p.window.pid)));
        let low = rules.is_some_and(|e| e.reg.holds(p.window.pid));
        assert_eq!(
            priority(p),
            if low {
                MEMORY_PRIORITY_BELOW_NORMAL
            } else {
                MEMORY_PRIORITY_NORMAL
            }
        );
    }
}
fn foreground_event(w: &Worker, engine: &mut Option<Engine>) -> f64 {
    let t = Instant::now();
    assert!(unsafe { SetForegroundWindow(w.window.h) }.as_bool());
    loop {
        let mut msg = MSG::default();
        unsafe {
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&msg);
            }
        }
        let pid = EVENT.swap(0, Ordering::Relaxed);
        if pid != 0 {
            if let Some(e) = engine {
                e.focus(pid);
            }
            if pid == w.window.pid {
                break;
            }
        }
        assert!(t.elapsed() < Duration::from_secs(2), "Sin evento de foco");
        std::thread::yield_now();
    }
    assert_eq!(monitor::foreground(), w.window.pid);
    assert_eq!(priority(w), MEMORY_PRIORITY_NORMAL);
    w.check(false);
    w.window.measure(0);
    let ms = t.elapsed().as_secs_f64() * 1000.;
    w.window.back();
    ms
}

pub fn run(args: &[String]) {
    let name = args.first().expect("--serie cpu | ram | bateria");
    let ram = name == "ram";
    let dc = name == "bateria";
    assert!(ram || dc || name == "cpu");
    let first: usize = args.get(1).map_or(1, |x| x.parse().unwrap());
    let last: usize = args.get(2).map_or(9, |x| x.parse().unwrap());
    assert!((1..=9).contains(&first) && (first..=9).contains(&last));
    let initial = supply();
    assert_eq!(
        initial.ac,
        u8::from(!dc),
        "La serie cpu/ram se hace conectada. La serie bateria requiere uso normal en batería."
    );
    assert!(!dc || (21..=100).contains(&initial.pct));
    assert!(unsafe { GetActiveProcessorCount(0xffff) } >= 12);
    let mut pages = Paging::new();
    let start = status();
    assert!(
        start.ullAvailPhys > 3072 * MIB
            && used(&start) < 78.
            && start.ullAvailPageFile > 6144 * MIB
    );
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    let root = env::current_dir().unwrap();
    let tmp = root.join(".tools").join(format!("serie-{stamp}"));
    let dir = root.join("mediciones").join(format!("{name}-{stamp}"));
    fs::create_dir_all(&dir).unwrap();
    println!("Serie {} · {} %", dir.display(), initial.pct);
    let mut store = store::Store::load(tmp.clone()).unwrap();
    let mut summary = File::create(dir.join("bloques.csv")).unwrap();
    let mut trace = File::create(dir.join("muestras.csv")).unwrap();
    let mut lat = File::create(dir.join("latencias.csv")).unwrap();
    writeln!(summary,"bloque,perfil,modo,segundos,trabajo_A,trabajo_B,retorno_ms,decisiones_RAM,decisiones_Eco,aplicaciones,restauraciones,recuperacion_s,reserva_max_MiB").unwrap();
    writeln!(trace,"bloque,perfil,modo,etapa,s,CPU_pct,RAM_pct,libre_MiB,paginas_s,AC,bateria_pct,ahorro,descarga_mW,ram_A,ram_B,eco_A,eco_B,io_A,io_B").unwrap();
    writeln!(lat, "bloque,perfil,modo,i,principal_ms,A_ms").unwrap();
    let probe = Window {
        h: HWND(ventana::spawn(0, 0) as *mut _),
        pid: std::process::id(),
    };
    let start = Instant::now();
    while monitor::foreground() != probe.pid {
        assert!(
            probe.valid() && start.elapsed() < Duration::from_secs(60),
            "Sin foco inicial"
        );
        std::thread::sleep(Duration::from_millis(500));
    }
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
    let threads = if ram { 1 } else { 3 };
    let w = [
        Worker::start(
            &tmp,
            1,
            &probe,
            &mut store,
            threads,
            if ram { 384 } else { 0 },
        ),
        Worker::start(&tmp, 2, &probe, &mut store, threads, 0),
    ];
    let a = &w[0].window;
    let b = &w[1].window;
    store
        .set_preference(&monitor::image(w[0].query.0).unwrap(), Preference::Protect)
        .unwrap();
    store
        .set_preference(&monitor::image(w[1].query.0).unwrap(), Preference::Early)
        .unwrap();
    drop(store);
    // Control y cuatro pares. Invertimos el orden en dos de ellos.
    let cases = [
        (None, false),
        (Some(Profile::Balanced), false),
        (Some(Profile::Balanced), true),
        (Some(Profile::Saving), true),
        (Some(Profile::Saving), false),
        (Some(Profile::Custom), false),
        (Some(Profile::Custom), true),
        (Some(Profile::Performance), true),
        (Some(Profile::Performance), false),
    ];
    for block in first..=last {
        let (profile, live) = cases[block - 1];
        let label = profile.map_or("Windows", Profile::label);
        let mode = if profile.is_none() {
            "Base"
        } else if live {
            "Real"
        } else {
            "Simulacion"
        };
        println!("Bloque {block} · {label} {mode}");
        confirm(&w, None);
        let mut engine = profile.map(|p| {
            let mut e = Engine::new(store::Store::load(tmp.clone()).unwrap()).unwrap();
            e.select_profile(p).unwrap();
            assert!(!e.live);
            e.live = live;
            e
        });
        let mut global = monitor::Monitor::default();
        let t0 = Instant::now();
        let mut prev = [false; 4];
        let (mut applied, mut restored, mut nr, mut ne) = (0, 0, 0, 0);
        let mut observation = |e: &mut Option<Engine>, phase: &str, pages: &mut Paging| {
            assert!(
                probe.valid() && a.valid() && b.valid() && monitor::foreground() == probe.pid,
                "Cambió el foco"
            );
            let supply = supply();
            assert!(
                supply.ac == initial.ac && (!dc || (21..=100).contains(&supply.pct)),
                "Cambio de alimentación o reserva"
            );
            let mem = status();
            let input = pages.read();
            if ram {
                safe(&mem, input)
            } else {
                assert!(used(&mem) < 80.);
            }
            assert!(global.sample());
            let mut flags = [false; 4];
            let mut io = [false; 2];
            if let Some(x) = e {
                pump(x);
                x.sample(false);
                assert!(!x.fault() && x.monitor.total > 0.);
                flags = [
                    x.reg.holds(a.pid),
                    x.reg.holds(b.pid),
                    x.eco.holds(a.pid),
                    x.eco.holds(b.pid),
                ];
                for (dst, p) in io.iter_mut().zip(&w) {
                    *dst = x
                        .monitor
                        .rows
                        .iter()
                        .find(|r| r.id.pid == p.window.pid)
                        .unwrap()
                        .busy_io;
                }
                assert!(!flags[1] && (ram || !flags[0]));
                assert!(dc || (!flags[2] && !flags[3]));
                if profile == Some(Profile::Performance) {
                    assert_eq!(flags, [false; 4]);
                }
                if profile == Some(Profile::Custom) {
                    assert!(!flags[0] && !flags[2]);
                }
            }
            confirm(&w, e.as_ref());
            for (i, &flag) in flags.iter().enumerate() {
                if flag && !prev[i] {
                    if i < 2 {
                        nr += 1
                    } else {
                        ne += 1
                    }
                    if live {
                        applied += 1;
                    }
                }
                if prev[i] && !flag && live {
                    restored += 1;
                }
            }
            prev = flags;
            writeln!(trace,"{block},{label},{mode},{phase},{:.4},{:.5},{:.5},{:.2},{input:.2},{},{},{},{},{},{},{},{},{},{}",t0.elapsed().as_secs_f64(),global.cpu.unwrap_or_default(),global.ram,mem.ullAvailPhys as f64/MIB as f64,supply.ac,supply.pct,supply.saver,supply.discharge.map(|x|x.to_string()).unwrap_or_default(),flags[0],flags[1],flags[2],flags[3],io[0],io[1]).unwrap();
            flags
        };
        let mut ballast: Vec<Vec<u8>> = Vec::new();
        let mut max_mib = 0;
        let warm = if dc { 18 } else { 4 };
        for j in 0..=warm {
            delay(t0 + Duration::from_millis(2500 * j));
            observation(&mut engine, "entrada", &mut pages);
        }
        if ram {
            // No paginar a propósito. Si no hay margen, terminar y soltar todo.
            let begin = Instant::now();
            let mut tick = begin;
            loop {
                let mem = status();
                safe(&mem, pages.read());
                assert!(probe.valid() && monitor::foreground() == probe.pid && supply().ac == 1);
                if used(&mem) >= 88.25 {
                    break;
                }
                assert!(
                    ballast.len() < 176 && begin.elapsed() < Duration::from_secs(45),
                    "El límite de reserva impide llegar al umbral"
                );
                assert!(mem.ullAvailPhys > 1764 * MIB && mem.ullAvailPageFile > 4200 * MIB);
                ballast.push(chunk(ballast.len()));
                if Instant::now() >= tick {
                    observation(&mut engine, "rampa", &mut pages);
                    tick = Instant::now() + Duration::from_millis(2500);
                }
                std::thread::sleep(Duration::from_millis(140));
            }
            max_mib = ballast.len() * 32;
            println!("Reserva temporal {max_mib} MiB. Comienza ventana de presión.");
        }
        let t = Instant::now();
        let start_count = [a.count(), b.count()];
        let requests = if ram { 300 } else { 200 };
        let mut data = Vec::with_capacity(requests);
        let mut last_flags = [false; 4];
        for i in 0..requests {
            delay(t + Duration::from_millis(100 * i as u64));
            assert!(monitor::foreground() == probe.pid);
            if ram {
                let m = status();
                safe(&m, pages.read());
                assert!(t.elapsed() < Duration::from_secs(33) && supply().ac == 1);
                if used(&m) < 88.15
                    && ballast.len() < 176
                    && m.ullAvailPhys > 1764 * MIB
                    && m.ullAvailPageFile > 4200 * MIB
                    && i % 5 == 0
                {
                    ballast.push(chunk(ballast.len()));
                    max_mib = max_mib.max(ballast.len() * 32);
                }
            }
            if i % 25 == 0 {
                last_flags = observation(&mut engine, "carga", &mut pages);
            }
            data.push((probe.measure(i), a.measure(i)));
        }
        delay(t + Duration::from_millis(100 * requests as u64));
        let seconds = t.elapsed().as_secs_f64();
        let completed = [a.count() - start_count[0], b.count() - start_count[1]];
        assert!(completed.iter().all(|&c| c > 0));
        let release = Instant::now();
        drop(ballast);
        let mut recovery = None;
        if ram {
            for j in 0..=9 {
                delay(release + Duration::from_millis(j * 2500));
                let flags = observation(&mut engine, "recuperacion", &mut pages);
                if last_flags[0] && !flags[0] && recovery.is_none() {
                    recovery = Some(release.elapsed().as_secs_f64());
                }
            }
            assert!(
                used(&status()) < 80. && engine.as_ref().is_none_or(|e| e.reg.count() == 0),
                "No se recuperó la RAM"
            );
        }
        let ms = foreground_event(&w[0], &mut engine);
        if live {
            restored += prev.into_iter().filter(|&v| v).count();
        }
        if let Some(e) = &mut engine {
            assert!(e.reset() && !e.fault());
            for file in ["pendientes.txt", "eco-pendientes.txt"] {
                assert!(e.store.pending(file).unwrap().is_empty());
            }
        }
        confirm(&w, None);
        assert_eq!(applied, restored);
        writeln!(summary,"{block},{label},{mode},{seconds:.6},{},{},{ms:.6},{nr},{ne},{applied},{restored},{},{max_mib}",completed[0],completed[1],recovery.map(|v|format!("{v:.4}")).unwrap_or_default()).unwrap();
        for (i, (main, aux)) in data.iter().enumerate() {
            writeln!(lat, "{block},{label},{mode},{i},{main:.6},{aux:.6}").unwrap();
        }
        trace.flush().unwrap();
        summary.flush().unwrap();
        lat.flush().unwrap();
        println!(
            "{} mosaicos. RAM {nr} Eco {ne} cambios reales {applied} restauraciones {restored}",
            completed[0] + completed[1]
        );
        std::thread::sleep(Duration::from_millis(500));
        assert_eq!(monitor::foreground(), probe.pid);
    }
    println!("Finalizado sin cambios pendientes.");
}
