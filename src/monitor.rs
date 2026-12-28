use std::{
    collections::{HashMap, HashSet},
    mem::size_of,
};
use windows::{
    Win32::{
        Foundation::*,
        System::{Diagnostics::ToolHelp::*, ProcessStatus::*, SystemInformation::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
    core::{BOOL, PWSTR},
};

pub struct Owned(pub HANDLE);
impl Drop for Owned {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct Id {
    pub pid: u32,
    pub born: u64,
}

pub struct Row {
    pub id: Id,
    pub name: String,
    pub path: String,
    pub cpu: Option<f64>,
    pub mib: f64,
    pub window: bool,
    pub footprint: crate::policy::Footprint,
    pub busy_io: bool,
    io: Option<u64>,
    ticks: u64,
}

pub fn pid_of(w: HWND) -> u32 {
    let mut id = 0;
    unsafe {
        GetWindowThreadProcessId(w, Some(&mut id));
    }
    id
}
pub fn foreground() -> u32 {
    pid_of(unsafe { GetForegroundWindow() })
}

pub fn windows_with_ui() -> HashSet<u32> {
    unsafe extern "system" fn collect(w: HWND, arg: LPARAM) -> BOOL {
        unsafe {
            if IsWindowVisible(w).as_bool()
                && GetWindowTextLengthW(w) > 0
                && GetWindowLongW(w, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 == 0
            {
                (*(arg.0 as *mut HashSet<u32>)).insert(pid_of(w));
            }
        }
        BOOL(1)
    }
    let mut result = HashSet::new();
    // EnumWindows llama al callback en este hilo antes de retornar.
    if unsafe { EnumWindows(Some(collect), LPARAM(&mut result as *mut _ as isize)) }.is_err() {
        result.clear();
    }
    result
}

fn ticks(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}

pub fn times(h: HANDLE) -> Option<(u64, u64)> {
    let [mut born, mut end, mut k, mut u] = [FILETIME::default(); 4];
    unsafe { GetProcessTimes(h, &mut born, &mut end, &mut k, &mut u) }.ok()?;
    Some((ticks(born), ticks(k) + ticks(u)))
}

pub fn image(h: HANDLE) -> Option<String> {
    let mut buf = [0u16; 2048];
    let mut n = buf.len() as u32;
    unsafe { QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n) }
        .ok()?;
    String::from_utf16(&buf[..n as usize]).ok()
}

pub fn sensitive(name: &str) -> bool {
    let n = name.to_lowercase();
    [
        "vgc.exe",
        "vgtray",
        "vgk.",
        "vanguard",
        "riot",
        "valorant",
        "faceit",
        "anticheat",
        "anti-cheat",
        "anti_cheat",
        "easyanti",
        "battleye",
        "beservice",
        "bedaisy",
        "xigncode",
        "gameguard",
        "equ8",
        "mhyprot",
        "nprotect",
        "antivirus",
        "defender",
        "msmpeng",
        "nissrv",
        "security",
        "avast",
        "avgsvc",
        "avp.exe",
        "eset",
        "ekrn",
        "kaspersky",
        "malwarebytes",
        "bitdefender",
        "norton",
        "mcafee",
        "sophos",
        "sentinel",
        "crowdstrike",
        "csfalcon",
        "mbam",
        "csrss.exe",
        "wininit.exe",
        "lsass.exe",
        "winlogon.exe",
        "smss.exe",
        "services.exe",
        "svchost.exe",
        "dwm.exe",
        "systemsettings.exe",
        "audiodg.exe",
        "sihost.exe",
        "explorer.exe",
    ]
    .iter()
    .any(|s| n.contains(s))
}

fn read_row(
    pid: u32,
    ui: &HashSet<u32>,
    old: &HashMap<Id, Row>,
    dt: u64,
    total_mib: f64,
) -> Option<Row> {
    let h = Owned(unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }.ok()?);
    let (born, t) = times(h.0)?;
    let id = Id { pid, born };
    let path = image(h.0)?;
    let name = path.rsplit('\\').next()?.to_string();
    let mut mem = PROCESS_MEMORY_COUNTERS::default();
    unsafe { K32GetProcessMemoryInfo(h.0, &mut mem, size_of::<PROCESS_MEMORY_COUNTERS>() as u32) }
        .ok()
        .ok()?;
    let cpu = old
        .get(&id)
        .filter(|_| dt > 0)
        .map(|v| (100. * t.saturating_sub(v.ticks) as f64 / dt as f64).min(100.));
    let mib = mem.WorkingSetSize as f64 / 1048576.;
    let previous = old.get(&id);
    let mut footprint = previous.map(|r| r.footprint).unwrap_or_default();
    footprint.observe(mib, total_mib);
    let mut counters = IO_COUNTERS::default();
    let io = (ui.contains(&pid) && unsafe { GetProcessIoCounters(h.0, &mut counters) }.is_ok())
        .then(|| {
            counters
                .ReadTransferCount
                .saturating_add(counters.WriteTransferCount)
        });
    // No intervenir sin una referencia válida o durante transferencias de datos.
    let busy_io = io
        .zip(previous.and_then(|r| r.io))
        .is_none_or(|(a, b)| a != b);
    Some(Row {
        id,
        name,
        path,
        cpu,
        mib,
        footprint,
        io,
        busy_io,
        window: ui.contains(&pid),
        ticks: t,
    })
}

#[derive(Default)]
pub struct Monitor {
    pub cpu: Option<f64>,
    pub ram: f64,
    pub available: f64,
    pub total: f64,
    pub rows: Vec<Row>,
    last: Option<(u64, u64)>,
    scan_time: u64,
}

impl Monitor {
    pub fn sample(&mut self) -> bool {
        let mut mem = MEMORYSTATUSEX {
            dwLength: size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        let [mut i, mut k, mut u] = [FILETIME::default(); 3];
        unsafe {
            if GlobalMemoryStatusEx(&mut mem).is_err()
                || mem.ullTotalPhys == 0
                || GetSystemTimes(Some(&mut i), Some(&mut k), Some(&mut u)).is_err()
            {
                return false;
            }
        }
        self.available = mem.ullAvailPhys as f64 / 1073741824.;
        self.total = mem.ullTotalPhys as f64 / 1073741824.;
        self.ram = 100. * (mem.ullTotalPhys - mem.ullAvailPhys) as f64 / mem.ullTotalPhys as f64;
        let (total, idle) = (ticks(k) + ticks(u), ticks(i));
        self.cpu = self.last.replace((total, idle)).and_then(|(t, prev)| {
            let dt = total.checked_sub(t)?;
            (dt > 0).then(|| 100. * dt.saturating_sub(idle.saturating_sub(prev)) as f64 / dt as f64)
        });
        true
    }

    pub fn scan(&mut self) {
        let old = self.rows.drain(..).map(|p| (p.id, p)).collect();
        let ui = windows_with_ui();
        let now = self.last.unwrap_or_default().0;
        let dt = now.saturating_sub(self.scan_time);
        self.scan_time = now;
        unsafe {
            let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).map(Owned) else {
                return;
            };
            let mut p = PROCESSENTRY32W {
                dwSize: size_of::<PROCESSENTRY32W>() as u32,
                ..Default::default()
            };
            let mut result = Process32FirstW(snapshot.0, &mut p);
            while result.is_ok() {
                let len = p
                    .szExeFile
                    .iter()
                    .position(|v| *v == 0)
                    .unwrap_or(p.szExeFile.len());
                if p.th32ProcessID > 4
                    && !sensitive(&String::from_utf16_lossy(&p.szExeFile[..len]))
                    && let Some(row) = read_row(p.th32ProcessID, &ui, &old, dt, self.total * 1024.)
                {
                    self.rows.push(row);
                }
                result = Process32NextW(snapshot.0, &mut p);
            }
        }
        self.rows.sort_by(|a, b| b.mib.total_cmp(&a.mib));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_counters() {
        let mut m = Monitor::default();
        assert!(m.sample() && (0.0..=100.).contains(&m.ram));
        m.scan();
        assert!(
            m.rows
                .iter()
                .any(|r| r.id.pid == std::process::id() && r.mib > 0.)
        );
        std::thread::sleep(std::time::Duration::from_millis(100));
        assert!(m.sample() && m.cpu.is_some());
        m.scan();
        assert!(m.rows.iter().any(|r| r.cpu.is_some()));
    }
}
