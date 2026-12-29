use super::*;
use std::{
    io::Read,
    process::{Command, Stdio},
};
use windows::Win32::System::Threading::WaitForSingleObject;

#[test]
fn process_fixture() {
    if env::var_os("PULSO_OWN_FIXTURE").is_some() {
        let mut buf = [0];
        if std::io::stdin().read_exact(&mut buf).is_ok() {
            std::process::exit(7);
        }
    }
}

#[test]
fn unexpected_exit_and_restart() {
    let mut ids = vec![];
    let mut s = Sessions::default();
    for _ in 0..2 {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(["--exact", "tests::process_fixture"])
            .env("PULSO_OWN_FIXTURE", "yes")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let (held, id, _) = identity(child.id()).unwrap();
        ids.push(id);
        s.consider(id, Confidence::Manual);
        s.confirm(id, Confidence::Manual);
        assert_eq!(unsafe { WaitForSingleObject(held.0, 0) }, WAIT_TIMEOUT);
        child.stdin.take().unwrap().write_all(&[1]).unwrap();
        assert_eq!(unsafe { WaitForSingleObject(held.0, 10000) }, WAIT_OBJECT_0);
        assert_eq!(child.wait().unwrap().code(), Some(7));
        assert_eq!(s.end(id), [Event(id, State::Finalizada)]);
        assert!(s.empty());
    }
    assert_ne!(ids[0], ids[1]);
}

#[test]
fn saves_by_path_and_rotates() {
    let dir = env::temp_dir().join(format!("pulso-gaming-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = env::current_exe().unwrap();
    let raw = path.to_str().unwrap();
    for (cmd, expected) in [
        ("juego", Preference::Game),
        ("excluir", Preference::Exclude),
        ("auto", Preference::Auto),
    ] {
        change(&dir, cmd, raw).unwrap();
        assert_eq!(
            preferences(&dir)
                .unwrap()
                .get(&key(raw))
                .copied()
                .unwrap_or_default(),
            expected
        );
    }
    for _ in 0..2 {
        fs::write(dir.join("eventos.csv"), vec![0u8; 262144]).unwrap();
        record(&dir, "eventos.csv", "campo", "valor").unwrap();
    }
    assert_eq!(
        fs::read_to_string(dir.join("eventos.csv")).unwrap(),
        "campo\nvalor\n"
    );
    for f in ["eventos.csv", "anterior-eventos.csv", "preferencias.tsv"] {
        fs::remove_file(dir.join(f)).unwrap();
    }
    fs::remove_dir(dir).unwrap();
}

#[test]
fn handle_limit() {
    let mut s = Sessions::default();
    for pid in 1..=17 {
        let id = Id { pid, born: 1 };
        s.consider(id, Confidence::High);
        s.confirm(id, Confidence::High);
    }
    assert!(s.get(Id { pid: 17, born: 1 }).is_none());
    for pid in 1..=16 {
        s.end(Id { pid, born: 1 });
    }
    assert!(s.empty());
}
