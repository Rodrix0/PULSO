mod native;
#[cfg(test)]
mod tests;
use native::*;
use pulso_gaming::*;
use std::{
    cell::Cell,
    collections::BTreeMap,
    env, fs,
    io::{self, BufRead, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use windows::{
    Win32::{
        Foundation::*,
        Storage::FileSystem::*,
        UI::{Accessibility::*, WindowsAndMessaging::*},
    },
    core::HSTRING,
};

thread_local! {static DIRTY:Cell<bool>=const{Cell::new(true)};}
unsafe extern "system" fn changed(
    _: HWINEVENTHOOK,
    _: u32,
    _: HWND,
    _: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    DIRTY.set(true)
}
struct Hook(HWINEVENTHOOK);
impl Drop for Hook {
    fn drop(&mut self) {
        unsafe {
            let _ = UnhookWinEvent(self.0);
        }
    }
}
fn local() -> io::Result<PathBuf> {
    let p = PathBuf::from(env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?)
        .join("PULSO-Gaming");
    fs::create_dir_all(&p)?;
    Ok(p)
}
fn key(p: &str) -> String {
    p.trim_start_matches(r"\\?\").to_lowercase()
}
fn preferences(dir: &Path) -> io::Result<BTreeMap<String, Preference>> {
    let path = dir.join("preferencias.tsv");
    let mut prefs = BTreeMap::new();
    if !path.try_exists()? {
        return Ok(prefs);
    }
    if path.metadata()?.len() > 262144 {
        return Err(io::ErrorKind::InvalidData.into());
    }
    for line in fs::read_to_string(path)?.lines() {
        let (v, p) = line.split_once('\t').ok_or(io::ErrorKind::InvalidData)?;
        prefs.insert(
            key(p),
            match v {
                "juego" => Preference::Game,
                "excluir" => Preference::Exclude,
                _ => return Err(io::ErrorKind::InvalidData.into()),
            },
        );
    }
    Ok(prefs)
}
fn change(dir: &Path, cmd: &str, raw: &str) -> io::Result<()> {
    let p = Path::new(raw);
    let path = if cmd == "auto" && p.is_absolute() && !p.exists() {
        p.to_owned()
    } else {
        p.canonicalize()?
    };
    let s = key(path.to_str().ok_or(io::ErrorKind::InvalidData)?);
    if !s.ends_with(".exe") || s.contains(['\r', '\n', '\t']) || (cmd != "auto" && !path.is_file())
    {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut prefs = preferences(dir)?;
    if cmd == "auto" {
        prefs.remove(&s);
    } else {
        prefs.insert(
            s,
            if cmd == "juego" {
                Preference::Game
            } else {
                Preference::Exclude
            },
        );
    }
    let mut out = String::new();
    for (k, v) in prefs {
        out += &format!(
            "{}\t{k}\n",
            if v == Preference::Game {
                "juego"
            } else {
                "excluir"
            }
        )
    }
    if out.len() > 262144 {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let tmp = dir.join(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, out)?;
    unsafe {
        MoveFileExW(
            &HSTRING::from(tmp.as_path()),
            &HSTRING::from(dir.join("preferencias.tsv").as_path()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    }
    .map_err(io::Error::other)
}
fn record(dir: &Path, file: &str, head: &str, row: &str) -> io::Result<()> {
    let path = dir.join(file);
    if path.metadata().is_ok_and(|m| m.len() >= 262144) {
        fs::rename(&path, dir.join(format!("anterior-{file}")))?;
    }
    let mut f = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    if f.metadata()?.len() == 0 {
        writeln!(f, "{head}")?
    }
    writeln!(f, "{row}")
}
struct Tracked {
    handle: Owned,
    name: String,
    e: Evidence,
    first: u64,
    due: Option<u64>,
    gpu: Option<Gpu>,
}
struct Observer {
    dir: PathBuf,
    session: Sessions,
    tracked: BTreeMap<Id, Tracked>,
    test: bool,
    start: Instant,
    basic: Basic,
    next: Option<u64>,
}
const HEADER: &str = "ms,pid,creacion,exe,estado,confianza,desde_foco_ms,motor,archivos,origen,manifiesto,padre,pantalla,gpu_pct";
impl Observer {
    fn now(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
    fn log(&self, id: Id, t: &Tracked, state: &str) -> io::Result<()> {
        let now = self.now();
        let e = t.e;
        let row = format!(
            "{now},{},{},\"{}\",{state},{:?},{},{},{},{},{},{},{},{}",
            id.pid,
            id.born,
            t.name,
            e.assess(),
            now - t.first,
            e.engine,
            e.runtime,
            e.platform,
            e.manifest,
            e.parent,
            e.fullscreen,
            e.gpu.map(|v| format!("{v:.2}")).unwrap_or_default()
        );
        record(&self.dir, "eventos.csv", HEADER, &row)
    }
    fn apply(&mut self, events: Vec<Event>) -> io::Result<()> {
        if events.is_empty() {
            return Ok(());
        }
        for Event(k, s) in events {
            if let Some(t) = self.tracked.get(&k) {
                self.log(k, t, &format!("{s:?}"))?
            }
            if matches!(s, State::Reposo | State::Finalizada) {
                self.tracked.remove(&k);
            }
        }
        let active = self
            .tracked
            .keys()
            .any(|k| self.session.get(*k) == Some(State::Activa));
        if !active {
            self.next = None;
            self.basic = Basic::default();
        } else if self.next.is_none() {
            self.sample()?
        }
        if self.session.empty() {
            record(
                &self.dir,
                "eventos.csv",
                HEADER,
                &format!("{},,,,Reposo,,,,,,,,,", self.now()),
            )?;
        }
        Ok(())
    }
    fn sample(&mut self) -> io::Result<()> {
        if let Some(values) = self.basic.sample()
            && self.test
            && let Some(k) = self
                .tracked
                .keys()
                .find(|k| self.session.get(**k) == Some(State::Activa))
        {
            record(
                &self.dir,
                "basico.csv",
                "ms,pid,cpu_pct,libre_MiB,compromiso_MiB,limite_MiB",
                &format!("{},{},{values}", self.now(), k.pid),
            )?;
        }
        self.next = Some(self.now() + 5000);
        Ok(())
    }
    fn focus(&mut self) -> io::Result<()> {
        let first = self.now();
        let (w, pid) = current();
        let Some((handle, id, p)) = identity(pid).filter(|_| visible(w)) else {
            let events = self.session.focus(None);
            return self.apply(events);
        };
        if self.tracked.contains_key(&id) {
            let events = self.session.focus(Some(id));
            return self.apply(events);
        }
        let prefs = preferences(&self.dir)?;
        let pref = prefs.get(&key(&p)).copied().unwrap_or_default();
        let mut e = if pref == Preference::Auto {
            clues(w, id, &p)
        } else {
            Evidence::default()
        };
        e.pref = pref;
        let confidence = e.assess();
        let t = Tracked {
            handle,
            name: basename(&p).to_string(),
            e,
            first,
            due: Some(first + 1200),
            gpu: None,
        };
        let events = self.session.consider(id, confidence);
        if self.session.get(id).is_some() {
            self.tracked.insert(id, t);
        } else if self.test {
            self.log(id, &t, "Ignorada")?
        }
        self.apply(events)
    }
    fn check(&mut self, k: Id) -> io::Result<()> {
        let (w, pid) = current();
        if k.pid != pid || !visible(w) {
            let ev = self.session.focus(None);
            self.apply(ev)?;
            return self.focus();
        }
        let now = self.now();
        let t = self.tracked.get_mut(&k).unwrap();
        t.due = None;
        if let Some(g) = t.gpu.take() {
            t.e.gpu = g.sample(pid)
        } else if t.e.assess() == Confidence::Medium
            && (t.e.platform || t.e.manifest || t.e.engine || t.e.runtime || t.e.parent)
            && let Some(g) = Gpu::start()
        {
            t.gpu = Some(g);
            t.due = Some(now + 1200);
            return Ok(());
        }
        let events = self.session.confirm(k, t.e.assess());
        self.apply(events)
    }
    fn run(&mut self, limit: Option<u64>) -> io::Result<()> {
        let hook = Hook(unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(changed),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            )
        });
        if hook.0.is_invalid() {
            return Err(io::Error::last_os_error());
        }
        record(&self.dir, "eventos.csv", HEADER, "0,,,,Reposo,,,,,,,,,")?;
        loop {
            if limit.is_some_and(|end| self.now() >= end) {
                return Ok(());
            }
            if DIRTY.replace(false) {
                self.focus()?
            }
            if let Some((&k, _)) = self
                .tracked
                .iter()
                .find(|(_, t)| t.due.is_some_and(|d| d <= self.now()))
            {
                self.check(k)?
            }
            if self.next.is_some_and(|d| d <= self.now()) {
                self.focus()?;
                if self.next.is_some() {
                    self.sample()?
                }
            }
            let due = self
                .tracked
                .values()
                .filter_map(|t| t.due)
                .chain(self.next)
                .chain(limit)
                .min();
            let wait = due
                .map(|d| d.saturating_sub(self.now()).min(u32::MAX as u64 - 1) as u32)
                .unwrap_or(u32::MAX);
            let handles: Vec<_> = self.tracked.values().map(|t| t.handle.0).collect();
            let result = unsafe {
                MsgWaitForMultipleObjectsEx(Some(&handles), wait, QS_ALLINPUT, MWMO_INPUTAVAILABLE)
            };
            if result == WAIT_FAILED {
                return Err(io::Error::last_os_error());
            }
            if let Some(k) = self.tracked.keys().nth(result.0 as usize).copied() {
                let ev = self.session.end(k);
                self.apply(ev)?;
            }
            let mut msg = MSG::default();
            unsafe {
                while PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_QUIT {
                        return Ok(());
                    }
                    DispatchMessageW(&msg);
                }
            }
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("observar");
    match cmd{
        "juego"|"excluir"|"auto"=>change(&local()?,cmd,args.get(1).ok_or("Falta la ruta")?)?,
        "analizar"=>{
            let mut win=pulso_metricas::Window::new(args.get(1).ok_or("Faltan segundos")?.parse()?)?;
            let f=fs::File::open(args.get(2).ok_or("Falta CSV de intervalos")?)?;
            for line in io::BufReader::new(f).lines().skip(1){
                let l=line?;let (t,m)=l.split_once(',').ok_or("Intervalo")?;
                win.push(pulso_metricas::Frame{time_s:t.parse()?,duration_ms:m.parse()?})?
            }
            let r=win.finish(2.,None,None)?;
            println!("cuadros,fps,low1,low01,p95_ms,p99_ms,tirones\n{},{},{},{},{},{},{}",r.n,r.fps,r.low1,r.low01,r.p95,r.p99,r.stutters.len())
        }
        "observar"|"prueba"=>{
            let seconds=args.get(1).map(|s|s.parse::<u32>()).transpose()?;
            if cmd=="prueba"&&seconds.is_none(){return Err("La prueba necesita una duración".into())}
            let mut obs=Observer{dir:local()?,session:Sessions::default(),tracked:BTreeMap::new(),test:cmd=="prueba",start:Instant::now(),basic:Basic::default(),next:None};
            obs.run(seconds.map(|s|s as u64*1000))?
        }
        _=>return Err("observar [segundos] | prueba segundos | juego/excluir/auto ruta.exe | analizar segundos intervalos.csv".into())
    }
    Ok(())
}
