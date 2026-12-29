use pulso_gaming::{Evidence, Id};
use std::{mem::size_of, path::Path};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{Diagnostics::ToolHelp::*, Performance::*, ProcessStatus::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::{PCWSTR, PWSTR, w},
};

pub struct Owned(pub HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
fn ticks(t: FILETIME) -> u64 {
    (t.dwHighDateTime as u64) << 32 | t.dwLowDateTime as u64
}
fn born(h: HANDLE) -> Option<u64> {
    let [mut a, mut b, mut c, mut d] = [FILETIME::default(); 4];
    unsafe { GetProcessTimes(h, &mut a, &mut b, &mut c, &mut d) }.ok()?;
    Some(ticks(a))
}
fn path(h: HANDLE) -> Option<String> {
    let mut buf = [0u16; 4096];
    let mut n = buf.len() as u32;
    unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n) }
        .ok()?;
    String::from_utf16(&buf[..n as usize]).ok()
}
pub fn current() -> (HWND, u32) {
    let mut pid = 0;
    let w = unsafe { GetForegroundWindow() };
    unsafe {
        GetWindowThreadProcessId(w, Some(&mut pid));
    }
    (w, pid)
}
pub fn identity(pid: u32) -> Option<(Owned, Id, String)> {
    if pid == 0 {
        return None;
    }
    let h = Owned(
        unsafe {
            OpenProcess(
                PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE,
                false,
                pid,
            )
        }
        .ok()?,
    );
    let id = Id {
        pid,
        born: born(h.0)?,
    };
    let p = path(h.0)?;
    Some((h, id, p))
}
fn launcher(n: &str) -> bool {
    matches!(
        n,
        "steam.exe"
            | "steamwebhelper.exe"
            | "epicgameslauncher.exe"
            | "epicwebhelper.exe"
            | "riotclientservices.exe"
            | "riotclientux.exe"
            | "rockstarservice.exe"
            | "launcher.exe"
            | "ubisoftconnect.exe"
            | "upc.exe"
            | "eadesktop.exe"
            | "ealauncher.exe"
            | "origin.exe"
            | "galaxyclient.exe"
            | "xboxpcapp.exe"
            | "gamelaunchhelper.exe"
            | "playnite.desktopapp.exe"
            | "battle.net.exe"
    )
}
fn blocked(n: &str) -> bool {
    launcher(n)
        || matches!(
            n,
            "chrome.exe"
                | "opera.exe"
                | "brave.exe"
                | "msedge.exe"
                | "firefox.exe"
                | "vivaldi.exe"
                | "discord.exe"
                | "discordcanary.exe"
                | "vlc.exe"
                | "mpv.exe"
                | "wmplayer.exe"
                | "spotify.exe"
                | "blender.exe"
                | "code.exe"
                | "devenv.exe"
                | "unrealeditor.exe"
                | "ue4editor.exe"
                | "unity.exe"
                | "explorer.exe"
                | "applicationframehost.exe"
                | "obs64.exe"
                | "chatgpt.exe"
                | "windowsTerminal.exe"
                | "windowsterminal.exe"
                | "powershell.exe"
                | "pwsh.exe"
                | "cmd.exe"
                | "notepad.exe"
                | "systemsettings.exe"
                | "taskmgr.exe"
                | "mstsc.exe"
                | "video.ui.exe"
                | "mediaplayer.exe"
        )
        || [
            "launcher",
            "crashreport",
            "crashhandler",
            "anti-cheat",
            "anticheat",
            "battleye",
            "vanguard",
            "vgtray",
            "riotclient",
            "webhelper",
            "updater",
            "unins",
            "redist",
            "overlay",
            "bootstrapper",
            "wallpaper",
            "helper.exe",
            "editor.exe",
        ]
        .iter()
        .any(|s| n.contains(s))
}
fn parent(id: Id) -> bool {
    // Una instantánea de metadatos solo para candidatos ambiguos. Sin abrir cada proceso.
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else {
            return false;
        };
        let s = Owned(snap);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        if Process32FirstW(s.0, &mut entry).is_err() {
            return false;
        }
        loop {
            if entry.th32ProcessID == id.pid {
                if let Some((_h, other, p)) = identity(entry.th32ParentProcessID) {
                    return other.born <= id.born && launcher(&basename(&p).to_lowercase());
                }
                return false;
            }
            if Process32NextW(s.0, &mut entry).is_err() {
                return false;
            }
        }
    }
}
pub fn basename(p: &str) -> &str {
    p.rsplit('\\').next().unwrap_or("")
}
pub fn visible(w: HWND) -> bool {
    unsafe {
        IsWindowVisible(w).as_bool()
            && !IsIconic(w).as_bool()
            && GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
    }
}
pub fn clues(w: HWND, id: Id, p: &str) -> Evidence {
    let lower = p.to_lowercase();
    let name = basename(&lower);
    let mut e = Evidence {
        excluded: blocked(name),
        ..Default::default()
    };
    if e.excluded {
        return e;
    }
    let mut class = [0u16; 256];
    unsafe {
        let n = GetClassNameW(w, &mut class);
        let class = String::from_utf16_lossy(&class[..n.max(0) as usize]).to_lowercase();
        e.engine = matches!(
            class.as_str(),
            "unitywndclass" | "unrealwindow" | "godot" | "godot_engine" | "valve001" | "cryengine"
        );
        let mut m = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let mut r = RECT::default();
        if GetClientRect(w, &mut r).is_ok() {
            e.large = r.right >= 480 && r.bottom >= 270;
            if GetMonitorInfoW(MonitorFromWindow(w, MONITOR_DEFAULTTONEAREST), &mut m).as_bool() {
                e.fullscreen = r.right >= m.rcMonitor.right - m.rcMonitor.left - 3
                    && r.bottom >= m.rcMonitor.bottom - m.rcMonitor.top - 3
            }
        }
    }
    e.platform = [
        r"\steamapps\common\",
        r"\epic games\",
        r"\xboxgames\",
        r"\riot games\",
        r"\rockstar games\",
        r"\ubisoft game launcher\games\",
        r"\ea games\",
        r"\origin games\",
        r"\gog games\",
        r"\gog galaxy\games\",
        r"\games\",
        r"\juegos\",
    ]
    .iter()
    .any(|s| lower.contains(s));
    // No recorrer bibliotecas, unidades remotas ni carpetas de Windows protegidas.
    if !p.starts_with(r"\\")
        && !lower.contains(r"\windowsapps\")
        && !lower.contains(r"\windows\")
        && (e.engine || e.platform || e.large || e.fullscreen)
        && let Some(dir) = Path::new(p).parent()
    {
        let stem = name.strip_suffix(".exe").unwrap_or(name);
        e.manifest =
            dir.join("MicrosoftGame.config").is_file() || dir.join("goggame.dll").is_file();
        e.runtime = (dir.join("UnityPlayer.dll").is_file()
            && dir.join(format!("{stem}_Data")).is_dir())
            || dir.join(format!("{stem}.pck")).is_file()
            || dir.join("steam_api64.dll").is_file()
            || dir.join("steam_api.dll").is_file()
            || dir.join("EOSSDK-Win64-Shipping.dll").is_file()
            || lower.contains(r"\binaries\win64\") && name.ends_with("-shipping.exe");
    }
    if (e.fullscreen || e.engine || e.runtime) && !e.platform && !e.manifest {
        e.parent = parent(id)
    }
    e
}
pub struct Gpu(PDH_HQUERY, PDH_HCOUNTER);
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.0);
        }
    }
}
impl Gpu {
    pub fn start() -> Option<Self> {
        unsafe {
            let mut q = PDH_HQUERY::default();
            if PdhOpenQueryW(PCWSTR::null(), 0, &mut q) != 0 {
                return None;
            }
            let mut g = Self(q, PDH_HCOUNTER::default());
            if PdhAddEnglishCounterW(q, w!(r"\GPU Engine(*)\Utilization Percentage"), 0, &mut g.1)
                != 0
                || PdhCollectQueryData(q) != 0
            {
                return None;
            }
            Some(g)
        }
    }
    pub fn sample(self, pid: u32) -> Option<f64> {
        unsafe {
            if PdhCollectQueryData(self.0) != 0 {
                return None;
            }
            let (mut bytes, mut count) = (0, 0);
            PdhGetFormattedCounterArrayW(self.1, PDH_FMT_DOUBLE, &mut bytes, &mut count, None);
            if !(1..=2_000_000).contains(&bytes) {
                return None;
            }
            let mut buf = vec![0u64; (bytes as usize).div_ceil(8)];
            let ptr = buf.as_mut_ptr().cast::<PDH_FMT_COUNTERVALUE_ITEM_W>();
            if PdhGetFormattedCounterArrayW(
                self.1,
                PDH_FMT_DOUBLE,
                &mut bytes,
                &mut count,
                Some(ptr),
            ) != 0
                || count as usize > buf.len() * 8 / size_of::<PDH_FMT_COUNTERVALUE_ITEM_W>()
            {
                return None;
            }
            let prefix = format!("pid_{pid}_");
            // PDH devuelve las cadenas y los elementos dentro del mismo búfer alineado.
            std::slice::from_raw_parts(ptr, count as usize)
                .iter()
                .filter_map(|item| {
                    if item.szName.is_null() || item.FmtValue.CStatus > 1 {
                        return None;
                    }
                    let name = item.szName.to_string().ok()?;
                    (name.starts_with(&prefix) && name.contains("engtype_3D"))
                        .then_some(item.FmtValue.Anonymous.doubleValue)
                })
                .reduce(f64::max)
        }
    }
}
#[derive(Default)]
pub struct Basic(Option<(u64, u64)>);
impl Basic {
    pub fn sample(&mut self) -> Option<String> {
        let mut m = PERFORMANCE_INFORMATION::default();
        unsafe { GetPerformanceInfo(&mut m, size_of::<PERFORMANCE_INFORMATION>() as u32) }.ok()?;
        let mib = |pages: usize| pages * m.PageSize / 1048576;
        let [mut idle, mut k, mut u] = [FILETIME::default(); 3];
        let mut load = String::new();
        if unsafe { GetSystemTimes(Some(&mut idle), Some(&mut k), Some(&mut u)) }.is_ok() {
            let (total, free) = (ticks(k) + ticks(u), ticks(idle));
            if let Some((a, b)) = self.0.replace((total, free))
                && total > a
                && free >= b
            {
                load = format!(
                    "{:.2}",
                    100. * (1. - (free - b) as f64 / (total - a) as f64)
                );
            }
        }
        Some(format!(
            "{load},{},{},{}",
            mib(m.PhysicalAvailable),
            mib(m.CommitTotal),
            mib(m.CommitLimit)
        ))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn helpers() {
        for n in [
            "steam.exe",
            "chrome.exe",
            "discord.exe",
            "code.exe",
            "blender.exe",
            "unrealeditor.exe",
            "vlc.exe",
            "enginecrashhandler.exe",
        ] {
            assert!(blocked(n))
        }
    }
}
