use crate::{
    energy::{self, Demand, Source},
    monitor::{self, Id, Owned, Row},
    profile::Profile,
    store::Store,
};
use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
};
use windows::{
    Win32::{
        Foundation::*,
        Security::*,
        System::{
            RemoteDesktop::ProcessIdToSessionId, SystemInformation::GetWindowsDirectoryW,
            Threading::*,
        },
    },
    core::BOOL,
};

pub fn candidate(path: &str) -> bool {
    let p = path.to_lowercase();
    let mut buf = [0u16; 512];
    let n = unsafe { GetWindowsDirectoryW(Some(&mut buf)) } as usize;
    if n == 0 || n >= buf.len() {
        return false;
    }
    let system = String::from_utf16_lossy(&buf[..n]).to_lowercase();
    p.as_bytes().get(1..3) == Some(b":\\")
        && p.ends_with(".exe")
        && !p.starts_with(&system)
        && !monitor::sensitive(&p)
        && ![
            r"\windows\",
            r"\windowsapps\",
            r"\windows defender",
            r"\programdata\",
            r"\drivers\",
            r"\driverstore\",
            r"\system32\",
            r"\syswow64\",
            r"\temp\",
            r"\pulso.exe",
            "firewall",
            "antimalware",
            "antitamper",
            "anti-tamper",
            "\\steamapps\\",
            "\\epic games\\",
            "\\xboxgames\\",
            "\\nvidia corporation\\",
            "\\amd\\",
            "\\intel\\",
            "\\microsoft\\edgewebview\\",
        ]
        .iter()
        .any(|s| p.contains(s))
}

fn session(pid: u32) -> Option<u32> {
    let mut value = 0;
    unsafe { ProcessIdToSessionId(pid, &mut value) }.ok()?;
    Some(value)
}

fn user(h: HANDLE) -> Option<Box<[usize; 64]>> {
    let mut token = HANDLE::default();
    unsafe { OpenProcessToken(h, TOKEN_QUERY, &mut token) }.ok()?;
    let token = Owned(token);
    let mut buffer = Box::new([0usize; 64]);
    let mut len = 0;
    unsafe {
        GetTokenInformation(
            token.0,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            size_of::<[usize; 64]>() as u32,
            &mut len,
        )
    }
    .ok()?;
    Some(buffer)
}

fn safe(h: HANDLE, id: Id, path: &str) -> Option<()> {
    let me = std::process::id();
    if id.pid == me
        || !candidate(path)
        || session(id.pid)? != session(me)?
        || session(me)? == 0
        || monitor::times(h)?.0 != id.born
        || monitor::image(h)? != path
    {
        return None;
    }
    unsafe {
        let mut critical = BOOL(1);
        IsProcessCritical(h, &mut critical).ok()?;
        let mut level = PROCESS_PROTECTION_LEVEL_INFORMATION::default();
        GetProcessInformation(
            h,
            ProcessProtectionLevelInfo,
            (&mut level as *mut PROCESS_PROTECTION_LEVEL_INFORMATION).cast(),
            size_of_val(&level) as u32,
        )
        .ok()?;
        if critical.as_bool() || level.ProtectionLevel != PROTECTION_LEVEL_NONE {
            return None;
        }
        let own = user(GetCurrentProcess())?;
        let other = user(h)?;
        // TOKEN_USER contiene punteros al interior de ambos búferes alineados.
        EqualSid(
            (*own.as_ptr().cast::<TOKEN_USER>()).User.Sid,
            (*other.as_ptr().cast::<TOKEN_USER>()).User.Sid,
        )
        .ok()
    }
}

fn priority(h: HANDLE) -> Option<MEMORY_PRIORITY> {
    let mut info = MEMORY_PRIORITY_INFORMATION::default();
    unsafe {
        GetProcessInformation(
            h,
            ProcessMemoryPriority,
            (&mut info as *mut MEMORY_PRIORITY_INFORMATION).cast(),
            size_of_val(&info) as u32,
        )
    }
    .ok()?;
    Some(info.MemoryPriority)
}
fn set(h: HANDLE, value: MEMORY_PRIORITY) -> bool {
    let info = MEMORY_PRIORITY_INFORMATION {
        MemoryPriority: value,
    };
    unsafe {
        SetProcessInformation(
            h,
            ProcessMemoryPriority,
            (&info as *const MEMORY_PRIORITY_INFORMATION).cast(),
            size_of_val(&info) as u32,
        )
    }
    .is_ok()
}

fn open(id: Id, path: &str, write: bool) -> Option<Owned> {
    let mut rights = PROCESS_QUERY_LIMITED_INFORMATION;
    if write {
        rights |= PROCESS_SET_INFORMATION;
    }
    let h = Owned(unsafe { OpenProcess(rights, false, id.pid) }.ok()?);
    safe(h.0, id, path)?;
    Some(h)
}

// Protección adicional para rutas ya autorizadas. Nunca bloquea restauraciones.
fn important(path: &str) -> bool {
    let name = path
        .rsplit('\\')
        .next()
        .unwrap_or(path)
        .to_ascii_lowercase();
    [
        "setup",
        "installer",
        "unins",
        "update",
        "download",
        "torrent",
        "compiler",
        "msbuild",
        "ffmpeg",
        "handbrake",
        "mediaplayer",
    ]
    .iter()
    .any(|s| name.contains(s))
        || matches!(
            name.as_str(),
            "vlc.exe"
                | "mpv.exe"
                | "spotify.exe"
                | "obs64.exe"
                | "wmplayer.exe"
                | "mpc-hc64.exe"
                | "cargo.exe"
                | "rustc.exe"
                | "cmake.exe"
                | "ninja.exe"
                | "devenv.exe"
                | "cl.exe"
                | "dotnet.exe"
                | "gcc.exe"
                | "clang.exe"
                | "curl.exe"
                | "wget.exe"
                | "aria2c.exe"
                | "steam.exe"
                | "firefox.exe"
                | "chrome.exe"
                | "msedge.exe"
                | "brave.exe"
                | "opera.exe"
        )
}
pub fn eligible(r: &Row) -> bool {
    r.window
        && !important(&r.path)
        && candidate(&r.path)
        && open(r.id, &r.path, false).is_some_and(|h| priority(h.0) == Some(MEMORY_PRIORITY_NORMAL))
}

struct Change {
    path: String,
    handle: Option<Owned>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Rule {
    #[default]
    Memory,
    Eco,
}
impl Rule {
    fn file(self) -> &'static str {
        match self {
            Self::Memory => "pendientes.txt",
            Self::Eco => "eco-pendientes.txt",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Memory => "RAM",
            Self::Eco => "EcoQoS",
        }
    }
    fn permitted(self, s: &Store, path: &str) -> bool {
        s.allowed.contains(path) && (self == Self::Memory || s.eco.contains(path))
    }
    fn available(self, h: HANDLE) -> bool {
        match self {
            Self::Memory => priority(h) == Some(MEMORY_PRIORITY_NORMAL),
            Self::Eco => energy::automatic(h),
        }
    }
    fn applied(self, h: HANDLE) -> Option<bool> {
        match self {
            Self::Memory => priority(h).map(|p| p == MEMORY_PRIORITY_BELOW_NORMAL),
            Self::Eco => energy::applied(h),
        }
    }
    fn apply(self, h: HANDLE) -> bool {
        self.available(h)
            && match self {
                Self::Memory => set(h, MEMORY_PRIORITY_BELOW_NORMAL),
                Self::Eco => Source::read() == Source::Battery && energy::set(h, true),
            }
    }
    fn restore(self, h: HANDLE) -> bool {
        match self.applied(h) {
            Some(true) => match self {
                Self::Memory => set(h, MEMORY_PRIORITY_NORMAL),
                Self::Eco => energy::set(h, false),
            },
            Some(_) => true, // otra aplicación ya cambió la prioridad
            None => false,
        }
    }
}

#[derive(Default)]
pub struct Regulator {
    rule: Rule,
    changes: HashMap<Id, Change>,
    pub fault: bool,
    dirty: bool,
}
impl Regulator {
    pub fn retain_demand(&mut self, s: &Store, demand: &Demand) {
        self.release(s, |id, _| !demand.ready(id));
    }
    pub fn eco() -> Self {
        Self {
            rule: Rule::Eco,
            ..Self::default()
        }
    }
    pub fn count(&self) -> usize {
        self.changes.len()
    }
    pub fn holds(&self, pid: u32) -> bool {
        self.changes.keys().any(|id| id.pid == pid)
    }
    fn save(&self, s: &Store) -> bool {
        s.journal(
            self.rule.file(),
            self.changes
                .iter()
                .filter(|(_, v)| v.handle.is_some())
                .map(|(&id, v)| (id, v.path.as_str())),
        )
        .is_ok()
    }
    pub fn recover(&mut self, s: &Store) -> bool {
        let Ok(items) = s.pending(self.rule.file()) else {
            return false;
        };
        if items.is_empty() {
            return true;
        }
        for (id, path) in items {
            if !self.rule.permitted(s, &path) || !candidate(&path) {
                return false;
            }
            let h = match unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id.pid) } {
                Ok(h) => Owned(h),
                Err(e) if e.code() == ERROR_INVALID_PARAMETER.to_hresult() => continue,
                Err(_) => return false,
            };
            let Some((born, _)) = monitor::times(h.0) else {
                return false;
            };
            if born != id.born || self.rule.applied(h.0) == Some(false) {
                continue;
            }
            let Some(h) = open(id, &path, true) else {
                return false;
            };
            self.changes.insert(
                id,
                Change {
                    path,
                    handle: Some(h),
                },
            );
        }
        self.reset(s) && self.save(s)
    }
    pub fn reset(&mut self, s: &Store) -> bool {
        self.release(s, |_, _| true);
        self.changes.is_empty() && !self.dirty
    }
    pub fn focus_path(&mut self, s: &Store, path: &str) {
        self.release(s, |_, v| v.path == path);
    }
    pub fn focus(&mut self, s: &Store, pid: u32) {
        if self.changes.is_empty() {
            return;
        }
        let paths: HashSet<_> = self
            .changes
            .iter()
            .filter(|(id, _)| id.pid == pid)
            .map(|(_, v)| v.path.clone())
            .collect();
        self.release(s, |_, v| pid == 0 || paths.contains(&v.path));
    }
    fn release(&mut self, s: &Store, mut should: impl FnMut(Id, &Change) -> bool) {
        let mut failed = false;
        self.changes.retain(|&id, v| {
            let ended = v.handle.as_ref().is_some_and(|h| {
                let mut code = 0;
                unsafe { GetExitCodeProcess(h.0, &mut code) }.is_ok()
                    && code != STILL_ACTIVE.0 as u32
            });
            if !ended && !should(id, v) {
                return true;
            }
            let action = if let Some(h) = &v.handle {
                if !ended && !self.rule.restore(h.0) {
                    failed = true;
                    return true;
                }
                self.dirty = true;
                if ended {
                    "Finalizó"
                } else {
                    "Revisión y restauración"
                }
            } else {
                "Simulación · restauraría"
            };
            s.log(&format!(
                "{} · {action} · {} · {}",
                self.rule.name(),
                id.pid,
                v.path
            ));
            false
        });
        if self.dirty {
            self.dirty = !self.save(s);
            failed |= self.dirty;
        }
        if failed && !self.fault {
            s.log("Error al restaurar o actualizar el diario. Se suspenden nuevas intervenciones.");
        }
        self.fault |= failed;
    }

    pub fn regulate(&mut self, s: &Store, rows: &[Row], live: bool, demand: Option<&Demand>) {
        if self.fault || s.allowed.is_empty() {
            self.reset(s);
            return;
        }
        let fg = monitor::foreground();
        if fg == 0 {
            self.reset(s);
            return;
        }
        let front = rows.iter().find(|r| r.id.pid == fg).map(|r| &r.path);
        if front.is_none() || (self.rule == Rule::Eco && demand.is_none()) {
            self.reset(s);
            return;
        }
        // La recuperación usa los permisos originales, incluso si el perfil nuevo
        // no permite iniciar esta intervención.
        let mut targets = rows
            .iter()
            .filter(|r| {
                self.rule.permitted(s, &r.path)
                    && match self.rule {
                        Rule::Memory => s.memory(&r.path) && r.footprint.significant,
                        Rule::Eco => s.trigger(&r.path).is_some(),
                    }
                    && demand.is_none_or(|d| d.ready(r.id))
                    && fg != r.id.pid
                    && front != Some(&r.path)
                    && r.window
                    && !r.busy_io
                    && !important(&r.path)
                    && candidate(&r.path)
            })
            .collect::<Vec<_>>();
        self.release(s, |id, _| !targets.iter().any(|r| r.id == id));
        let limited = self.rule == Rule::Eco && s.profile() == Profile::Balanced;
        if limited {
            // Conservar la intervención elegible, evitando rotación entre muestras.
            targets.sort_by(|a, b| {
                b.cpu
                    .unwrap_or_default()
                    .total_cmp(&a.cpu.unwrap_or_default())
                    .then_with(|| a.id.born.cmp(&b.id.born))
                    .then_with(|| a.id.pid.cmp(&b.id.pid))
            });
        }
        for r in targets {
            if limited && !self.changes.is_empty() {
                break;
            }
            if self.fault
                || self.changes.contains_key(&r.id)
                || !open(r.id, &r.path, false).is_some_and(|h| self.rule.available(h.0))
            {
                continue;
            }
            let handle = if live {
                let Some(h) = open(r.id, &r.path, true) else {
                    continue;
                };
                if !self.rule.available(h.0) {
                    continue;
                }
                Some(h)
            } else {
                None
            };
            self.changes.insert(
                r.id,
                Change {
                    path: r.path.clone(),
                    handle,
                },
            );
            if live && !self.save(s) {
                self.changes.remove(&r.id);
                self.fault = true;
                s.log("Error de escritura. Se suspenden nuevas intervenciones.");
                break;
            }
            let changed = monitor::foreground() == fg
                && self.changes[&r.id]
                    .handle
                    .as_ref()
                    .is_none_or(|h| self.rule.apply(h.0));
            if !changed {
                self.changes.remove(&r.id);
                if live && !self.save(s) {
                    self.dirty = true;
                    self.fault = true;
                }
                continue;
            }
            let action = if live {
                "Aplicada"
            } else {
                "Simulación · aplicaría"
            };
            s.log(&format!(
                "{} · {action} · {} · {}",
                self.rule.name(),
                r.id.pid,
                r.path
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_dirty_journal_before_exit() {
        let base = std::env::temp_dir().join(format!("pulso-retry-{}", std::process::id()));
        let store = Store::load(base.clone()).unwrap();
        let mut reg = Regulator {
            dirty: true,
            ..Default::default()
        };
        let block = base.join("pendientes.txt.tmp");
        std::fs::create_dir(&block).unwrap();
        assert!(!reg.reset(&store));
        assert!(reg.fault && reg.dirty);
        std::fs::remove_dir(block).unwrap();
        assert!(reg.reset(&store));
        assert!(!reg.dirty && reg.fault);
        assert!(store.pending("pendientes.txt").unwrap().is_empty());
        std::fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn guards() {
        for exe in [
            "vlc.exe",
            "MSBuild.exe",
            "setup64.exe",
            "Chrome.exe",
            "Downloader.exe",
            "obs64.exe",
        ] {
            assert!(important(exe));
        }
        for path in [
            r"C:\Windows\notepad.exe",
            r"C:\Games\Riot Vanguard\vgc.exe",
            r"D:\Tools\EasyAntiCheat_EOS.exe",
            r"D:\Battleye\test.exe",
            r"C:\Program Files\Windows Defender\MsMpEng.exe",
            r"\\host\share\app.exe",
            r"C:\x\pulso.exe",
        ] {
            assert!(!candidate(path), "{path}");
        }
        assert!(candidate(r"C:\Program Files\Editor\texto.exe"));
    }
    #[test]
    fn native_roundtrip_on_test_process_only() {
        let h = unsafe { GetCurrentProcess() };
        assert_eq!(priority(h), Some(MEMORY_PRIORITY_NORMAL));
        assert!(set(h, MEMORY_PRIORITY_BELOW_NORMAL));
        let read = priority(h);
        assert!(Rule::Memory.restore(h));
        assert_eq!(read, Some(MEMORY_PRIORITY_BELOW_NORMAL));
        assert_eq!(priority(h), Some(MEMORY_PRIORITY_NORMAL));
    }
}

#[cfg(test)]
mod desktop_tests;
