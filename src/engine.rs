use crate::{
    energy::{Demand, Source},
    monitor::{Monitor, foreground},
    policy::{self, Pressure},
    regulator::Regulator,
    store::Store,
};
use std::time::{Duration, Instant};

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
        self.reg.focus(&self.store, pid);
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
        let battery = self.source == Source::Battery && !self.store.eco.is_empty();
        let scan = self.last_scan.is_none_or(|t| {
            t.elapsed() >= Duration::from_millis(if shown || high || battery { 4750 } else { 9750 })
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
        if high {
            self.reg
                .regulate(&self.store, &self.monitor.rows, self.live, None);
        } else if self.reg.count() > 0 {
            self.reg.reset(&self.store);
        }
        if battery && scan && !self.fault() {
            self.demand.sample(
                self.start.elapsed(),
                &self.store,
                &self.monitor.rows,
                foreground(),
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
