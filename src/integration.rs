use std::{env, fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use windows::{
    Win32::{
        Foundation::*,
        System::Registry::*,
        UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
    },
    core::{PCWSTR, PWSTR, w},
};

const RUN: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Run");
const NAME: PCWSTR = w!("PULSO");
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn command() -> Option<String> {
    Some(format!("\"{}\" --tray", env::current_exe().ok()?.to_str()?))
}
pub fn startup() -> Option<bool> {
    let mut buf = [0u16; 4096];
    let mut bytes = size_of_val(&buf) as u32;
    let r = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            RUN,
            NAME,
            RRF_RT_REG_SZ,
            None,
            Some(buf.as_mut_ptr().cast()),
            Some(&mut bytes),
        )
    };
    match r {
        ERROR_FILE_NOT_FOUND => Some(false),
        ERROR_SUCCESS
            if String::from_utf16(&buf[..(bytes as usize / 2).saturating_sub(1)]).ok()?
                == command()? =>
        {
            Some(true)
        }
        _ => None,
    }
}
pub fn toggle_startup() -> bool {
    unsafe {
        match startup() {
            Some(true) => RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) == ERROR_SUCCESS,
            Some(false) => {
                let Some(value) = command() else { return false };
                let value = wide(&value);
                RegSetKeyValueW(
                    HKEY_CURRENT_USER,
                    RUN,
                    NAME,
                    REG_SZ.0,
                    Some(value.as_ptr().cast()),
                    (value.len() * 2) as u32,
                ) == ERROR_SUCCESS
            }
            None => false,
        }
    }
}

pub fn entries() -> Vec<String> {
    let mut list = Vec::new();
    for (base, view, scope) in [
        (HKEY_CURRENT_USER, KEY_WOW64_64KEY, "Usuario"),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_64KEY, "Equipo"),
        (HKEY_LOCAL_MACHINE, KEY_WOW64_32KEY, "Equipo x86"),
    ] {
        unsafe {
            let mut key = HKEY::default();
            if RegOpenKeyExW(base, RUN, None, KEY_QUERY_VALUE | view, &mut key) != ERROR_SUCCESS {
                continue;
            }
            let mut buf = [0u16; 16384];
            for i in 0..4096 {
                let mut n = buf.len() as u32;
                if RegEnumValueW(
                    key,
                    i,
                    Some(PWSTR(buf.as_mut_ptr())),
                    &mut n,
                    None,
                    None,
                    None,
                    None,
                ) != ERROR_SUCCESS
                {
                    break;
                }
                list.push(format!(
                    "  {scope:12}  ·  {}",
                    String::from_utf16_lossy(&buf[..n as usize])
                ));
            }
            let _ = RegCloseKey(key);
        }
    }
    for (var, scope) in [("APPDATA", "Carpeta"), ("ProgramData", "Común")] {
        if let Some(root) = env::var_os(var)
            && let Ok(dir) = fs::read_dir(
                PathBuf::from(root).join(r"Microsoft\Windows\Start Menu\Programs\Startup"),
            )
        {
            for item in dir.flatten() {
                let name = item.file_name();
                if !name.eq_ignore_ascii_case("desktop.ini") {
                    list.push(format!("  {scope:12}  ·  {}", name.to_string_lossy()));
                }
            }
        }
    }
    list.sort();
    list
}
pub fn settings() -> bool {
    unsafe {
        ShellExecuteW(
            None,
            w!("open"),
            w!("ms-settings:startupapps"),
            None,
            None,
            SW_SHOWNORMAL,
        )
        .0 as isize
            > 32
    }
}

// Los cmdlets de Windows se ejecutan solo al pedir el diagnóstico.
pub fn security() -> Vec<String> {
    let mut lines = vec![
        "  Microsoft Defender     Sin datos".to_string(),
        "  Protección en tiempo real     Sin datos".into(),
        "  Firewall · Dominio     Sin datos".into(),
        "  Firewall · Privado     Sin datos".into(),
        "  Firewall · Público     Sin datos".into(),
    ];
    let Some(root) = env::var_os("SystemRoot") else {
        return lines;
    };
    let script = r#"
    $ProgressPreference='SilentlyContinue'
    try {
        $d=Defender\Get-MpComputerStatus -ErrorAction Stop
        if ($null -ne $d.AntivirusEnabled) { '0='+[int]$d.AntivirusEnabled }
        if ($null -ne $d.RealTimeProtectionEnabled) { '1='+[int]$d.RealTimeProtectionEnabled }
    } catch {}
    try {
        foreach($p in (NetSecurity\Get-NetFirewallProfile -PolicyStore ActiveStore -ErrorAction Stop)) {
            $i=@{Domain=2;Private=3;Public=4}[$p.Name]
            if ($null -ne $i -and $null -ne $p.Enabled) { "$i="+[int]$p.Enabled }
        }
    } catch {}
    "#;
    let out =
        Command::new(PathBuf::from(root).join(r"System32\WindowsPowerShell\v1.0\powershell.exe"))
            .creation_flags(0x08000000)
            .args([
                "-NoLogo",
                "-NonInteractive",
                "-NoProfile",
                "-Command",
                script,
            ])
            .output();
    if let Ok(output) = out {
        for line in String::from_utf8_lossy(&output.stdout).lines() {
            if let Some((i, v)) = line.trim().split_once('=')
                && let Ok(index) = i.parse::<usize>()
                && let Some(row) = lines.get_mut(index)
            {
                let state = match v {
                    "1" => "Activo",
                    "0" => "Inactivo",
                    _ => continue,
                };
                *row = row.replace("Sin datos", state);
            }
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn read_startup() {
        let _ = startup();
        for entry in entries() {
            assert!(!entry.trim().is_empty())
        }
        assert!(command().unwrap().ends_with("\" --tray"));
    }
    #[test]
    fn read_security() {
        let result = security();
        assert_eq!(result.len(), 5);
        println!("{}", result.join("\n"));
    }
}
