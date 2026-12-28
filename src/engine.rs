use crate::{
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
        if !reg.recover(&store) {
            return Err("No se pudo verificar la restauración pendiente. Cerrá de forma normal la aplicación afectada y volvé a abrir PULSO. Revisá pendientes.txt si el problema persiste.".into());
        }
        Ok(Self {
            store,
            reg,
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
        self.reg.reset(&self.store)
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
        let scan = self.last_scan.is_none_or(|t| {
            t.elapsed() >= Duration::from_millis(if shown || high { 4750 } else { 9750 })
        });
        if scan {
            self.monitor.scan();
            self.last_scan = Some(Instant::now());
        }
        if high {
            self.reg.focus(&self.store, foreground());
            self.reg
                .regulate(&self.store, &self.monitor.rows, self.live);
        } else if self.reg.count() > 0 {
            self.reg.reset(&self.store);
        }
    }
}
impl Drop for Engine {
    fn drop(&mut self) {
        self.reg.reset(&self.store);
    }
}
