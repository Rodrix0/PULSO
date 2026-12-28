use crate::{
    monitor::Id,
    profile::{Preference, Profile, Trigger},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{self, Write},
    os::windows::ffi::OsStrExt,
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};
use windows::{Win32::Storage::FileSystem::*, core::PCWSTR};

pub struct Store {
    pub root: PathBuf,
    pub allowed: BTreeSet<String>,
    pub eco: BTreeSet<String>,
    profile: Profile,
    preferences: BTreeMap<String, Preference>,
}

impl Store {
    pub fn load(root: PathBuf) -> io::Result<Self> {
        fs::create_dir_all(&root)?;
        let mut s = Self {
            root,
            allowed: BTreeSet::new(),
            eco: BTreeSet::new(),
            profile: Profile::default(),
            preferences: BTreeMap::new(),
        };
        let profile = s.read("perfil.txt")?;
        if !profile.is_empty() {
            s.profile = Profile::ALL
                .into_iter()
                .find(|p| p.label() == profile.trim())
                .unwrap_or(Profile::Performance);
        }
        let list = s.read("permitidas.txt")?;
        for line in list.lines().filter(|l| !l.is_empty()) {
            let (pref, line) = if let Some(rest) = line.strip_prefix("personal\t") {
                let (tag, entry) = rest.split_once('\t').ok_or(io::ErrorKind::InvalidData)?;
                let pref = Preference::ALL
                    .into_iter()
                    .find(|p| p.label() == tag)
                    .ok_or(io::ErrorKind::InvalidData)?;
                (pref, entry)
            } else {
                (Preference::Normal, line)
            };
            let path = line.strip_prefix("eco\t").unwrap_or(line);
            if path.is_empty() || path.contains('\t') || !s.allowed.insert(path.to_owned()) {
                return Err(io::ErrorKind::InvalidData.into());
            }
            if pref != Preference::Normal {
                s.preferences.insert(path.to_owned(), pref);
            }
            if line.starts_with("eco\t") {
                s.eco.insert(path.to_owned());
            }
        }
        Ok(s)
    }
    pub fn profile(&self) -> Profile {
        self.profile
    }
    pub fn select(&mut self, p: Profile) -> io::Result<()> {
        self.write("perfil.txt", p.label())?;
        self.profile = p;
        Ok(())
    }
    pub fn preference(&self, path: &str) -> Preference {
        self.preferences.get(path).copied().unwrap_or_default()
    }
    pub fn set_preference(&mut self, path: &str, pref: Preference) -> io::Result<()> {
        if !self.allowed.contains(path) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut prefs = self.preferences.clone();
        prefs.insert(path.to_owned(), pref);
        self.permissions(self.allowed.clone(), self.eco.clone(), prefs)
    }
    pub fn trigger(&self, path: &str) -> Option<Trigger> {
        if !self.eco.contains(path) || !self.allowed.contains(path) {
            return None;
        }
        self.profile.trigger(self.preference(path))
    }
    pub fn memory(&self, path: &str) -> bool {
        self.allowed.contains(path) && self.profile.memory(self.preference(path))
    }
    fn read(&self, name: &str) -> io::Result<String> {
        match fs::read_to_string(self.root.join(name)) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(String::new()),
            v => v,
        }
    }
    fn write(&self, name: &str, data: &str) -> io::Result<()> {
        let temp = self.root.join(format!("{name}.tmp"));
        let dest = self.root.join(name);
        let mut f = fs::File::create(&temp)?;
        f.write_all(data.as_bytes())?;
        f.sync_all()?;
        drop(f);
        let wide = |p: PathBuf| p.as_os_str().encode_wide().chain([0]).collect::<Vec<_>>();
        unsafe {
            MoveFileExW(
                PCWSTR(wide(temp).as_ptr()),
                PCWSTR(wide(dest).as_ptr()),
                MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
            )
        }?;
        Ok(())
    }
    pub fn toggle(&mut self, path: &str) -> io::Result<()> {
        let mut next = self.allowed.clone();
        if !next.remove(path) {
            next.insert(path.to_owned());
        }
        let mut eco = self.eco.clone();
        eco.remove(path);
        let mut prefs = self.preferences.clone();
        prefs.remove(path);
        self.permissions(next, eco, prefs)
    }
    pub fn toggle_eco(&mut self, path: &str) -> io::Result<()> {
        if !self.allowed.contains(path) {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let mut next = self.eco.clone();
        if !next.remove(path) {
            next.insert(path.to_owned());
        }
        self.permissions(self.allowed.clone(), next, self.preferences.clone())
    }
    fn permissions(
        &mut self,
        allowed: BTreeSet<String>,
        eco: BTreeSet<String>,
        prefs: BTreeMap<String, Preference>,
    ) -> io::Result<()> {
        let data = allowed
            .iter()
            .map(|p| {
                let entry = if eco.contains(p) {
                    format!("eco\t{p}")
                } else {
                    p.clone()
                };
                match prefs.get(p) {
                    Some(pref) if *pref != Preference::Normal => {
                        format!("personal\t{}\t{entry}", pref.label())
                    }
                    _ => entry,
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        self.write("permitidas.txt", &data)?;
        self.allowed = allowed;
        self.eco = eco;
        self.preferences = prefs;
        Ok(())
    }
    pub fn journal<'a>(
        &self,
        file: &str,
        items: impl Iterator<Item = (Id, &'a str)>,
    ) -> io::Result<()> {
        let s = items
            .map(|(id, path)| format!("{}\t{}\t{path}\n", id.pid, id.born))
            .collect::<String>();
        self.write(file, &s)
    }
    pub fn pending(&self, file: &str) -> io::Result<Vec<(Id, String)>> {
        self.read(file)?
            .lines()
            .map(|line| {
                let mut parts = line.splitn(3, '\t');
                let invalid = || io::Error::from(io::ErrorKind::InvalidData);
                let pid = parts
                    .next()
                    .ok_or_else(invalid)?
                    .parse()
                    .map_err(|_| invalid())?;
                let born = parts
                    .next()
                    .ok_or_else(invalid)?
                    .parse()
                    .map_err(|_| invalid())?;
                Ok((Id { pid, born }, parts.next().ok_or_else(invalid)?.into()))
            })
            .collect()
    }

    pub fn log(&self, msg: &str) {
        let path = self.root.join("acciones.log");
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let entry = format!("{stamp}  {msg}");
        if fs::metadata(&path).is_ok_and(|m| m.len() + entry.len() as u64 + 1 > 65536)
            && fs::rename(&path, self.root.join("anterior.log")).is_err()
        {
            return;
        }
        if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(f, "{entry}");
        }
    }
    pub fn history(&self) -> Vec<String> {
        self.read("acciones.log")
            .unwrap_or_default()
            .lines()
            .rev()
            .take(120)
            .map(str::to_owned)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profile_changes_never_grant_permissions_or_keep_live_mode() {
        let dir = std::env::temp_dir().join(format!(
            "pulso-profiles-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let path = r"C:\Apps\Prueba.exe";
        let mut s = Store::load(dir.clone()).unwrap();
        assert_eq!(s.profile(), Profile::Balanced);
        assert!(s.set_preference(path, Preference::Early).is_err());
        s.toggle(path).unwrap();
        s.select(Profile::Custom).unwrap();
        s.set_preference(path, Preference::Early).unwrap();
        assert_eq!(s.trigger(path), None);
        s.toggle_eco(path).unwrap();
        let s = Store::load(dir.clone()).unwrap();
        assert_eq!(s.profile(), Profile::Custom);
        assert_eq!(s.trigger(path), Some(Trigger::Early));
        let mut e = crate::engine::Engine::new(s).unwrap();
        e.live = true;
        e.configure(path, Preference::Protect).unwrap();
        assert!(!e.live && !e.store.memory(path) && e.store.trigger(path).is_none());
        e.live = true;
        e.select_profile(Profile::Balanced).unwrap();
        assert!(!e.live && e.store.memory(path));
        assert_eq!(e.store.trigger(path), Some(Trigger::Normal));
        drop(e);
        let mut s = Store::load(dir.clone()).unwrap();
        assert_eq!(s.preference(path), Preference::Protect);
        s.toggle(path).unwrap();
        s.toggle(path).unwrap();
        assert_eq!(s.preference(path), Preference::Normal);
        assert!(s.trigger(path).is_none());
        s.write("perfil.txt", "desconocido").unwrap();
        let s = Store::load(dir.clone()).unwrap();
        assert_eq!(s.profile(), Profile::Performance);
        assert!(!s.memory(path));
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn roundtrip_and_rotation() {
        let dir = std::env::temp_dir().join(format!(
            "pulso-test-{}-{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut s = Store::load(dir.clone()).unwrap();
        let path = r"C:\Aplicaciones\Árbol.exe";
        s.toggle(path).unwrap();
        let mut s = Store::load(dir.clone()).unwrap();
        assert!(s.allowed.contains(path));
        let id = Id { pid: 12, born: 321 };
        assert!(s.eco.is_empty());
        s.toggle_eco(path).unwrap();
        let mut s = Store::load(dir.clone()).unwrap();
        assert!(s.eco.contains(path) && s.allowed.contains(path));
        s.journal("pendientes.txt", [(id, path)].into_iter())
            .unwrap();
        assert_eq!(
            s.pending("pendientes.txt").unwrap(),
            vec![(id, path.into())]
        );
        s.toggle(path).unwrap();
        assert!(s.allowed.is_empty());
        assert!(s.eco.is_empty());
        assert!(s.toggle_eco(path).is_err());
        for _ in 0..140 {
            s.log(&"a".repeat(1024));
        }
        for name in ["acciones.log", "anterior.log"] {
            assert!(fs::metadata(dir.join(name)).unwrap().len() <= 65536);
        }
        fs::remove_dir_all(dir).unwrap();
    }
}
