//! Integración optativa. Solo se autoriza una copia hija del ejecutable de pruebas.
use super::*;
use std::{
    env, fs,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
const GROW: u32 = WM_APP + 88;

#[test]
#[ignore = "ventana auxiliar para la prueba de escritorio"]
fn fixture() {
    if env::var_os("PULSO_TEST_WINDOW").is_none() {
        return;
    }
    unsafe {
        let window = CreateWindowExW(
            WS_EX_NOACTIVATE,
            w!("STATIC"),
            w!("PULSO prueba"),
            WS_POPUP,
            -3000,
            -3000,
            8,
            8,
            None,
            None,
            None,
            None,
        )
        .unwrap();
        let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
        let mut blocks = Vec::<Vec<u8>>::new();
        let start = Instant::now();
        while start.elapsed().as_secs() < 15 {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                if msg.message == GROW
                    && blocks.len() < 3
                    && env::var_os("PULSO_TEST_RAM").is_some()
                {
                    let mut m = monitor::Monitor::default();
                    assert!(m.sample() && m.available > 3. && m.ram < 78.);
                    let mut data = vec![0u8; 80 * 1048576];
                    for (i, page) in data.chunks_mut(4096).enumerate() {
                        page[..8].copy_from_slice(&(i as u64).to_le_bytes());
                    }
                    blocks.push(data);
                }
                DispatchMessageW(&msg);
            }
            if !IsWindow(Some(window)).as_bool() {
                return;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = DestroyWindow(window);
    }
}

#[test]
#[ignore = "prueba de memoria acotada sobre un proceso auxiliar"]
fn bounded_ram() {
    use crate::{
        policy::Pressure,
        profile::{Preference, Profile},
    };
    let mut m = monitor::Monitor::default();
    assert!(m.sample() && m.available > 3.5 && m.ram < 75.);
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "regulator::desktop_tests::fixture"])
        .env("PULSO_TEST_WINDOW", "1")
        .env("PULSO_TEST_RAM", "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let start = Instant::now();
    while !monitor::windows_with_ui().contains(&pid) {
        assert!(start.elapsed().as_secs() < 5);
        std::thread::sleep(Duration::from_millis(100));
    }
    let window = unsafe { FindWindowW(w!("STATIC"), w!("PULSO prueba")) }.unwrap();
    assert_eq!(monitor::pid_of(window), pid);
    let mut observed_growth = false;
    for step in 0..=3 {
        if step > 0 {
            unsafe { PostMessageW(Some(window), GROW, WPARAM(0), LPARAM(0)) }.unwrap();
            std::thread::sleep(Duration::from_millis(450));
        }
        assert!(m.sample());
        m.scan();
        let row = m.rows.iter().find(|r| r.id.pid == pid).unwrap();
        println!(
            "Muestra {step} · {:.2} MiB · crecimiento {} · entrada/salida {}",
            row.mib, row.footprint.growing, row.busy_io
        );
        if step < 2 {
            assert!(!row.footprint.significant);
        }
        observed_growth |= row.footprint.growing;
    }
    assert!(observed_growth);
    let front = monitor::foreground();
    assert_ne!(front, 0);
    if !m.rows.iter().any(|r| r.id.pid == front) {
        let reference = m
            .rows
            .iter_mut()
            .find(|r| r.id.pid == std::process::id())
            .unwrap();
        reference.id.pid = front;
        reference.path = "referencia".into();
    }
    let r = m.rows.iter().find(|r| r.id.pid == pid).unwrap();
    assert!(!r.busy_io && r.footprint.significant);
    let dir = env::temp_dir().join(format!("pulso-growth-{}-{}", pid, r.id.born));
    let mut s = Store::load(dir.clone()).unwrap();
    let h = open(r.id, &r.path, false).unwrap();
    s.toggle(&r.path).unwrap();
    s.set_preference(&r.path, Preference::Protect).unwrap();
    for p in Profile::ALL {
        s.select(p).unwrap();
        for live in [false, true] {
            let mut reg = Regulator::default();
            let mut pressure = Pressure::default();
            let eligible = matches!(p, Profile::Balanced | Profile::Saving);
            for t in 0..=45 {
                let high = pressure.sample(Duration::from_secs(t), if t < 30 { 89. } else { 79. });
                if high {
                    reg.regulate(&s, &m.rows, live, None);
                } else {
                    assert!(reg.reset(&s));
                }
                let active = eligible && (20..45).contains(&t);
                assert_eq!(reg.holds(pid), active);
                assert_eq!(
                    priority(h.0),
                    Some(if live && active {
                        MEMORY_PRIORITY_BELOW_NORMAL
                    } else {
                        MEMORY_PRIORITY_NORMAL
                    })
                );
            }
            assert!(s.pending("pendientes.txt").unwrap().is_empty());
        }
    }
    unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) }.unwrap();
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
#[ignore = "requiere escritorio interactivo y foco"]
fn controlled_app() {
    let mut child = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "regulator::desktop_tests::fixture"])
        .env("PULSO_TEST_WINDOW", "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let start = Instant::now();
    while !monitor::windows_with_ui().contains(&pid) {
        assert!(start.elapsed().as_secs() < 6);
        std::thread::sleep(Duration::from_millis(100));
    }
    let mut m = monitor::Monitor::default();
    assert!(m.sample());
    m.scan();
    let target = m.rows.iter_mut().find(|r| r.id.pid == pid).unwrap();
    // Señales sintéticas sobre el auxiliar real.
    target.footprint.significant = true;
    target.busy_io = false;
    if !m.rows.iter().any(|r| r.id.pid == monitor::foreground()) {
        let reference = m
            .rows
            .iter_mut()
            .find(|r| r.id.pid != pid && r.id.pid != std::process::id())
            .unwrap();
        reference.id.pid = monitor::foreground();
        reference.path = "referencia".into();
    }
    let r = m.rows.iter().find(|r| r.id.pid == pid).unwrap();
    let dir = env::temp_dir().join(format!("pulso-control-{pid}-{}", r.id.born));
    let mut s = Store::load(dir.clone()).unwrap();
    let mut reg = Regulator::default();
    assert!(eligible(r));
    assert!(
        open(
            Id {
                pid,
                born: r.id.born + 1
            },
            &r.path,
            false
        )
        .is_none()
    );
    let h = open(r.id, &r.path, false).unwrap();
    assert_ne!(monitor::foreground(), 0);
    reg.regulate(&s, &m.rows, true, None);
    assert_eq!(reg.count(), 0);
    s.toggle(&r.path).unwrap();
    {
        use crate::profile::{Preference, Profile};
        let mut e = crate::engine::Engine::new(Store::load(dir.clone()).unwrap()).unwrap();
        e.live = true;
        e.reg.regulate(&e.store, &m.rows, e.live, None);
        assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
        e.select_profile(Profile::Performance).unwrap();
        assert!(!e.live);
        assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
        assert!(e.store.pending("pendientes.txt").unwrap().is_empty());
        e.reg.regulate(&e.store, &m.rows, true, None);
        assert_eq!(e.reg.count(), 0);
        e.select_profile(Profile::Custom).unwrap();
        e.configure(&r.path, Preference::Protect).unwrap();
        e.reg.regulate(&e.store, &m.rows, true, None);
        assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
        e.configure(&r.path, Preference::Memory).unwrap();
        e.reg.regulate(&e.store, &m.rows, true, None);
        assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
        e.configure(&r.path, Preference::Normal).unwrap();
        assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
        e.select_profile(Profile::Balanced).unwrap();
        if Source::read() == Source::Plugged {
            for n in 0..24 {
                assert_eq!(Source::read(), Source::Plugged);
                e.live = true;
                for t in 0..=20 {
                    e.pressure.sample(Duration::from_secs(t), 89.);
                }
                assert!(e.pressure.high);
                e.reg.regulate(&e.store, &m.rows, e.live, None);
                assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
                assert_eq!(e.store.pending(Rule::Memory.file()).unwrap().len(), 1);
                e.power_changed();
                assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
                match n % 3 {
                    0 => e.focus(0),
                    1 => e.reg.focus_path(&e.store, &r.path),
                    _ => assert!(e.reset()),
                }
                assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
                assert!(e.reset() && !e.fault() && !e.pressure.high);
                assert!(!e.pressure.sample(Duration::from_secs(600), 89.));
                assert!(e.reset());
                assert!(energy::automatic(h.0));
                for file in [Rule::Memory.file(), Rule::Eco.file()] {
                    assert!(e.store.pending(file).unwrap().is_empty());
                }
            }
            println!("24 ciclos en corriente con prioridad nativa restaurada y diarios vacíos");
        }
    }
    reg.regulate(&s, &m.rows, false, None);
    assert_eq!(reg.count(), 1);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending("pendientes.txt").unwrap().is_empty());
    reg.focus(&s, pid);
    assert_eq!(reg.count(), 0);
    reg.regulate(&s, &m.rows, true, None);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    assert_eq!(s.pending("pendientes.txt").unwrap().len(), 1);
    reg.focus(&s, pid);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending("pendientes.txt").unwrap().is_empty());
    reg.regulate(&s, &m.rows, true, None);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    drop(reg);
    let mut next = Regulator::default();
    assert!(next.recover(&s));
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending("pendientes.txt").unwrap().is_empty());
    // Solo la ventana auxiliar. La prueba no depende de desenchufar el equipo.
    assert!(!Rule::Eco.permitted(&s, &r.path));
    s.toggle_eco(&r.path).unwrap();
    assert!(Rule::Eco.permitted(&s, &r.path));
    let writable = open(r.id, &r.path, true).unwrap();
    assert_eq!(energy::state(h.0), Some((0, 0)));
    if Source::read() == Source::Plugged {
        assert!(!Rule::Eco.apply(writable.0));
        assert!(energy::automatic(h.0));
    }
    // En corriente solo se comprueba un diario obsoleto. No forzar EcoQoS.
    s.journal(Rule::Eco.file(), [(r.id, r.path.as_str())].into_iter())
        .unwrap();
    if Source::read() == Source::Battery {
        assert!(Rule::Eco.apply(writable.0));
        assert_eq!(energy::applied(h.0), Some(true));
    }
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(Regulator::eco().recover(&s));
    assert!(energy::automatic(h.0));
    assert!(s.pending(Rule::Eco.file()).unwrap().is_empty());
    // Usamos el PID real del auxiliar, pero sin consumir CPU artificialmente.
    // La entrada de foco se usa solo para clasificar la ventana, nunca para escribir.
    let id = r.id;
    let front = monitor::foreground();
    assert_ne!(front, 0);
    assert_ne!(front, pid);
    assert_ne!(front, std::process::id());
    m.rows
        .retain(|row| row.id.pid == pid || row.id.pid == std::process::id());
    let fg = m.rows.iter_mut().find(|row| row.id.pid != pid).unwrap();
    fg.id.pid = front;
    fg.path = String::from("ventana de referencia");
    fg.window = false;
    m.rows.iter_mut().find(|row| row.id == id).unwrap().cpu = Some(3.);
    let mut demand = Demand::default();
    let mut eco = Regulator::eco();
    for t in (0..30).step_by(5) {
        demand.sample(Duration::from_secs(t), &s, &m.rows, front, true);
        assert!(!demand.ready(id));
    }
    demand.sample(Duration::from_secs(30), &s, &m.rows, front, true);
    assert!(demand.ready(id));
    eco.regulate(&s, &m.rows, false, Some(&demand));
    assert_eq!(eco.count(), 1);
    assert!(energy::automatic(h.0));
    assert!(s.pending(Rule::Eco.file()).unwrap().is_empty());
    eco.focus(&s, pid);
    assert_eq!(eco.count(), 0);
    let power = Source::read();
    println!("Prueba de la regla EcoQoS con fuente {power:?}");
    eco.regulate(&s, &m.rows, true, Some(&demand));
    assert_eq!(energy::applied(h.0), Some(power == Source::Battery));
    demand.focus(pid, &m.rows);
    assert!(!demand.ready(id));
    eco.retain_demand(&s, &demand);
    assert!(energy::automatic(h.0));
    assert!(s.pending(Rule::Eco.file()).unwrap().is_empty());
    unsafe {
        let window = FindWindowW(w!("STATIC"), w!("PULSO prueba")).unwrap();
        assert_eq!(monitor::pid_of(window), pid);
        PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
    }
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}

// El auxiliar que modifica la prioridad sale por sí mismo sin ejecutar Drop.
// La ventana afectada sobrevive y solo admite la ruta de esta prueba.
#[test]
#[ignore = "subproceso de la prueba de reinicio"]
fn interrupted_writer() {
    if env::var_os("PULSO_TEST_EXIT").is_none() {
        return;
    }
    let child = Command::new(env::current_exe().unwrap())
        .args(["--ignored", "--exact", "regulator::desktop_tests::fixture"])
        .env("PULSO_TEST_WINDOW", "1")
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let pid = child.id();
    let now = Instant::now();
    while !monitor::windows_with_ui().contains(&pid) {
        assert!(now.elapsed().as_secs() < 5);
        std::thread::sleep(Duration::from_millis(100));
    }
    let mut m = monitor::Monitor::default();
    assert!(m.sample());
    m.scan();
    let target = m.rows.iter().find(|r| r.id.pid == pid).unwrap();
    let dir = env::temp_dir().join(format!("pulso-exit-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut s = Store::load(dir).unwrap();
    s.toggle(&target.path).unwrap();
    let h = open(target.id, &target.path, true).unwrap();
    s.journal(
        Rule::Memory.file(),
        [(target.id, target.path.as_str())].into_iter(),
    )
    .unwrap();
    assert!(Rule::Memory.apply(h.0));
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    drop(child);
    std::process::exit(23);
}

#[test]
#[ignore = "requiere escritorio interactivo"]
fn restart_after_exit() {
    let mut writer = Command::new(env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "regulator::desktop_tests::interrupted_writer",
        ])
        .env("PULSO_TEST_EXIT", "1")
        .spawn()
        .unwrap();
    let dir = env::temp_dir().join(format!("pulso-exit-{}", writer.id()));
    assert_eq!(writer.wait().unwrap().code(), Some(23));
    let s = Store::load(dir.clone()).unwrap();
    let rows = s.pending(Rule::Memory.file()).unwrap();
    let (id, path) = &rows[0];
    assert_eq!(std::path::Path::new(path), env::current_exe().unwrap());
    let h = open(*id, path, false).unwrap();
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    let e = crate::engine::Engine::new(s).unwrap();
    assert!(!e.live && !e.fault());
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(e.store.pending(Rule::Memory.file()).unwrap().is_empty());
    unsafe {
        let window = FindWindowW(w!("STATIC"), w!("PULSO prueba")).unwrap();
        assert_eq!(monitor::pid_of(window), id.pid);
        PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
    }
    drop(e);
    fs::remove_dir_all(dir).unwrap();
}
