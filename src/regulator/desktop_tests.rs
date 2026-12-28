//! Integración optativa. Solo se autoriza una copia hija del ejecutable de pruebas.
use super::*;
use std::{
    env, fs,
    process::{Command, Stdio},
    time::{Duration, Instant},
};
use windows::{Win32::UI::WindowsAndMessaging::*, core::w};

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
        let start = Instant::now();
        while start.elapsed().as_secs() < 15 {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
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
    s.journal(Rule::Eco.file(), [(r.id, r.path.as_str())].into_iter())
        .unwrap();
    assert!(energy::set(writable.0, true));
    assert_eq!(energy::applied(h.0), Some(true));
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
        demand.sample(Duration::from_secs(t), &s, &m.rows, front);
        assert!(!demand.ready(id));
    }
    demand.sample(Duration::from_secs(30), &s, &m.rows, front);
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
