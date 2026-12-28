use std::time::Duration;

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
