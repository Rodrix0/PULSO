use crate::{
    energy::{Demand, Source},
    monitor::{Monitor, foreground},
    policy::{self, Pressure},
    profile::{Preference, Profile},
    regulator::Regulator,
    store::Store,
};
use std::time::{Duration, Instant};

// No iniciar una reducción de CPU por una tarea aislada con el equipo
// prácticamente libre. La salida conserva la histéresis por proceso.
fn system_busy(cpu: Option<f64>, processors: usize) -> bool {
    processors > 0 && cpu.is_some_and(|load| load * processors as f64 >= 100.)
}

pub struct Engine {
    pub store: Store,
    pub monitor: Monitor,
    pub pressure: Pressure,
    pub reg: Regulator,
    pub eco: Regulator,
    pub source: Source,
    demand: Demand,
    pub paused: bool,
    pub live: bool,
    pub alert: String,
    start: Instant,
    last_scan: Option<Instant>,
    last_alert: Option<Instant>,
    processors: usize,
}

impl Engine {
    pub fn new(store: Store) -> Result<Self, String> {
        let mut reg = Regulator::default();
        let mut eco = Regulator::eco();
        let ram_ok = reg.recover(&store);
        let eco_ok = eco.recover(&store);
        if !ram_ok || !eco_ok {
            return Err("No se pudo verificar la restauración pendiente. Cerrá de forma normal la aplicación afectada y volvé a abrir PULSO. Revisá pendientes.txt y eco-pendientes.txt si el problema persiste.".into());
        }
        Ok(Self {
            store,
            reg,
            eco,
            source: Source::read(),
            demand: Demand::default(),
            monitor: Monitor::default(),
            pressure: Pressure::default(),
            paused: false,
            live: false,
            alert: String::new(),
            start: Instant::now(),
            last_scan: None,
            last_alert: None,
            processors: std::thread::available_parallelism().map_or(1, usize::from),
        })
    }
    pub fn reset(&mut self) -> bool {
        self.pressure = Pressure::default();
        self.last_scan = None;
        self.alert.clear();
        self.monitor = Monitor::default();
        self.demand.clear();
        let ram_ok = self.reg.reset(&self.store);
        self.eco.reset(&self.store) && ram_ok
    }
    fn prepare_policy_change(&mut self) -> std::io::Result<()> {
        self.live = false;
        if !self.reset() || self.fault() {
            return Err(std::io::Error::other(
                "Restauración pendiente. Revisá el registro.",
            ));
        }
        Ok(())
    }
    pub fn select_profile(&mut self, profile: Profile) -> std::io::Result<()> {
        self.prepare_policy_change()?;
        self.store.select(profile)?;
        self.store
            .log(&format!("Perfil · {} · simulación", profile.label()));
        Ok(())
    }
    pub fn configure(&mut self, path: &str, pref: Preference) -> std::io::Result<()> {
        self.prepare_policy_change()?;
        self.store.set_preference(path, pref)?;
        self.store.log(&format!(
            "Regla personal · {} · {path} · simulación",
            pref.label()
        ));
        Ok(())
    }
    pub fn fault(&self) -> bool {
        self.reg.fault || self.eco.fault
    }
    pub fn power_changed(&mut self) {
        self.source = Source::read();
        if self.source != Source::Battery {
            self.demand.clear();
            self.eco.reset(&self.store);
        }
    }
    pub fn focus(&mut self, pid: u32) {
        self.demand.focus(pid, &self.monitor.rows);
        if self.reg.count() > 0 {
            if let Some(row) = self.monitor.rows.iter().find(|row| row.id.pid == pid) {
                self.reg.focus_path(&self.store, &row.path);
            } else {
                self.reg.reset(&self.store);
            }
        }
        self.eco.focus(&self.store, pid);
        if self.eco.count() > 0 {
            self.eco.retain_demand(&self.store, &self.demand);
        }
    }
    pub fn sample(&mut self, shown: bool) {
        if self.paused {
            return;
        }
        let prev = self.monitor.cpu.map(|cpu| (cpu, self.monitor.ram));
        if !self.monitor.sample() {
            self.reset();
            self.alert = "Sin muestra · regulación suspendida".into();
            return;
        }
        if self.last_alert.is_none_or(|t| t.elapsed().as_secs() > 30) {
            self.alert.clear();
        }
        if let (Some(old), Some(cpu)) = (prev, self.monitor.cpu)
            && let Some(label) = policy::spike(old, (cpu, self.monitor.ram))
            && self.last_alert.is_none_or(|t| t.elapsed().as_secs() >= 30)
        {
            self.alert = format!(
                "Pico de {label} · CPU {cpu:.0} % · RAM {:.1} %",
                self.monitor.ram
            );
            self.store.log(&self.alert);
            self.last_alert = Some(Instant::now());
        }
        let high = self.pressure.sample(self.start.elapsed(), self.monitor.ram);
        self.power_changed();
        let battery = self.source == Source::Battery
            && self
                .store
                .eco
                .iter()
                .any(|p| self.store.trigger(p).is_some());
        let scan = self.last_scan.is_none_or(|t| {
            let period = if shown || high || battery { 4750 } else { 9750 };
            t.elapsed() >= Duration::from_millis(period)
                && (shown || battery || self.store.allowed.iter().any(|p| self.store.memory(p)))
        });
        if scan {
            self.monitor.scan();
            self.last_scan = Some(Instant::now());
        }
        if self.fault() {
            self.reg.reset(&self.store);
            self.eco.reset(&self.store);
            self.demand.clear();
            return;
        }
        if high || battery {
            self.focus(foreground());
        }
        if high && self.store.profile() != Profile::Performance {
            if scan {
                self.reg
                    .regulate(&self.store, &self.monitor.rows, self.live, None);
            }
        } else if self.reg.count() > 0 {
            self.reg.reset(&self.store);
        }
        if battery && scan && !self.fault() {
            self.demand.sample(
                self.start.elapsed(),
                &self.store,
                &self.monitor.rows,
                foreground(),
                system_busy(self.monitor.cpu, self.processors),
            );
            self.eco.regulate(
                &self.store,
                &self.monitor.rows,
                self.live,
                Some(&self.demand),
            );
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.reg.reset(&self.store);
        self.eco.reset(&self.store);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tray_scans_follow_applicable_rules() {
        let dir = std::env::temp_dir().join(format!("pulso-scan-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let path = r"C:\Apps\Prueba.exe";
        let mut e = Engine::new(Store::load(dir.clone()).unwrap()).unwrap();
        e.store.toggle(path).unwrap();
        e.store.toggle_eco(path).unwrap();
        e.configure(path, Preference::Protect).unwrap();
        for profile in Profile::ALL {
            e.select_profile(profile).unwrap();
            e.sample(false);
            assert!(e.last_scan.is_some() && !e.monitor.rows.is_empty());
            let old = Instant::now() - Duration::from_secs(12);
            e.last_scan = Some(old);
            e.sample(false);
            assert_eq!(
                e.last_scan != Some(old),
                matches!(profile, Profile::Balanced | Profile::Saving)
            );
            assert!(e.monitor.total > 0. && e.monitor.available > 0.);
            e.last_scan = Some(old);
            e.sample(true);
            assert_ne!(e.last_scan, Some(old));
        }
        e.configure(path, Preference::Memory).unwrap();
        let old = Instant::now() - Duration::from_secs(12);
        e.last_scan = Some(old);
        e.sample(false);
        assert_ne!(e.last_scan, Some(old));
        drop(e);
        std::fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn system_load_in_logical_processors() {
        assert!(!system_busy(None, 16));
        assert!(!system_busy(Some(3.), 16));
        assert!(system_busy(Some(6.25), 16));
        assert!(system_busy(Some(38.), 16));
    }
}
