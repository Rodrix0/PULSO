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
    reg.regulate(&s, &m.rows, true);
    assert_eq!(reg.count(), 0);
    s.toggle(&r.path).unwrap();
    reg.regulate(&s, &m.rows, false);
    assert_eq!(reg.count(), 1);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending().unwrap().is_empty());
    reg.focus(&s, pid);
    assert_eq!(reg.count(), 0);
    reg.regulate(&s, &m.rows, true);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    assert_eq!(s.pending().unwrap().len(), 1);
    reg.focus(&s, pid);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending().unwrap().is_empty());
    reg.regulate(&s, &m.rows, true);
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_BELOW_NORMAL));
    drop(reg);
    let mut next = Regulator::default();
    assert!(next.recover(&s));
    assert_eq!(priority(h.0), Some(MEMORY_PRIORITY_NORMAL));
    assert!(s.pending().unwrap().is_empty());
    unsafe {
        let window = FindWindowW(w!("STATIC"), w!("PULSO prueba")).unwrap();
        assert_eq!(monitor::pid_of(window), pid);
        PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)).unwrap();
    }
    assert!(child.wait().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}
