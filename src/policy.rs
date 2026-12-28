use std::time::Duration;

// Solo se conserva la ventana de las tres últimas muestras de cada instancia.
#[derive(Default, Clone, Copy)]
pub struct Footprint {
    prior: Option<f64>,
    last: Option<f64>,
    pub significant: bool,
    pub growing: bool,
}
impl Footprint {
    pub fn observe(&mut self, mib: f64, total_mib: f64) {
        // Al 88 % queda un 12 % libre. Se filtran procesos pequeños respecto
        // a esa reserva. El margen de salida evita ciclos al cruzar el límite.
        let cutoff = total_mib * 0.12 / 8.;
        self.growing =
            matches!((self.prior,self.last),(Some(a),Some(b)) if a<b && b<mib && mib-a>=cutoff/2.);
        self.significant = total_mib > 0.
            && (self.growing
                || self.last.is_some_and(|b| b.min(mib) >= cutoff)
                || (self.significant && mib >= cutoff / 2.));
        self.prior = self.last;
        self.last = Some(mib);
    }
}

#[derive(Default)]
pub struct Pressure {
    pub high: bool,
    since: Option<Duration>,
    last: Option<Duration>,
}

impl Pressure {
    pub fn sample(&mut self, now: Duration, used: f64) -> bool {
        // Suspensión o mensajes demorados no acreditan tiempo bajo presión.
        if self
            .last
            .is_some_and(|t| now.saturating_sub(t) > Duration::from_secs(6))
        {
            *self = Self::default();
        }
        self.last = Some(now);
        let (condition, seconds) = if self.high {
            (used < 80., 15)
        } else {
            (used > 88., 20)
        };
        if !condition {
            self.since = None;
        } else if now.saturating_sub(*self.since.get_or_insert(now)) >= Duration::from_secs(seconds)
        {
            self.high = !self.high;
            self.since = None;
        }
        self.high
    }

    pub fn label(&self) -> String {
        if let (Some(t), Some(now)) = (self.since, self.last) {
            let state = if self.high {
                "Recuperación"
            } else {
                "RAM alta"
            };
            format!("{state} · {} s", (now - t).as_secs())
        } else if self.high {
            "Presión sostenida".into()
        } else {
            "En observación".into()
        }
    }
}

pub fn spike(last: (f64, f64), sample: (f64, f64)) -> Option<&'static str> {
    match (sample.0 - last.0 >= 25., sample.1 - last.1 >= 5.) {
        (true, true) => Some("CPU y RAM"),
        (true, false) => Some("CPU"),
        (false, true) => Some("RAM"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn memory_size_growth_and_hysteresis() {
        let mut v = Footprint::default();
        for (mib, significant, growing) in [
            (40., false, false),
            (45., false, false),
            (190., true, true),
            (160., true, false),
            (60., false, false),
            (700., false, false),
            (40., false, false),
            (350., false, false),
            (350., true, false),
        ] {
            v.observe(mib, 16384.);
            assert_eq!((v.significant, v.growing), (significant, growing), "{mib}");
        }
    }
    fn feed(p: &mut Pressure, a: u64, b: u64, x: f64) -> bool {
        for t in a..=b {
            p.sample(Duration::from_secs(t), x);
        }
        p.high
    }
    #[test]
    fn exact_thresholds() {
        let mut p = Pressure::default();
        assert!(!feed(&mut p, 0, 30, 88.));
        assert!(!feed(&mut p, 31, 50, 88.01));
        assert!(feed(&mut p, 51, 51, 89.));
        assert!(feed(&mut p, 52, 82, 80.));
        assert!(feed(&mut p, 83, 97, 79.99));
        assert!(!feed(&mut p, 98, 98, 79.99));
    }
    #[test]
    fn interrupted_intervals() {
        let mut p = Pressure::default();
        assert!(!feed(&mut p, 0, 19, 90.));
        assert!(!feed(&mut p, 20, 20, 87.));
        assert!(!feed(&mut p, 21, 39, 91.));
        assert!(!feed(&mut p, 60, 79, 91.));
        assert!(feed(&mut p, 80, 80, 91.));
        assert!(feed(&mut p, 81, 95, 70.));
        assert!(feed(&mut p, 96, 96, 85.));
        assert!(feed(&mut p, 97, 111, 70.));
        assert!(!feed(&mut p, 125, 125, 90.));
    }
    #[test]
    fn spikes_only_upward() {
        assert_eq!(spike((60., 30.), (85., 35.)), Some("CPU y RAM"));
        assert_eq!(spike((90., 60.), (15., 20.)), None);
    }
}
