use crate::{
    monitor::{Id, Row},
    store::Store,
};
use std::{collections::HashMap, time::Duration};
use windows::Win32::{
    Foundation::HANDLE,
    System::{Power::*, Threading::*},
};

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    #[default]
    Unknown,
    Battery,
    Plugged,
}
impl Source {
    fn decode(s: SYSTEM_POWER_STATUS) -> Self {
        match s.ACLineStatus {
            1 => Self::Plugged,
            0 if s.BatteryFlag & (128 | 8) == 0 => Self::Battery,
            _ => Self::Unknown,
        }
    }
    pub fn read() -> Self {
        let mut status = SYSTEM_POWER_STATUS::default();
        if unsafe { GetSystemPowerStatus(&mut status) }.is_ok() {
            Self::decode(status)
        } else {
            Self::Unknown
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Self::Battery => "Batería",
            Self::Plugged => "Enchufado",
            Self::Unknown => "Energía desconocida",
        }
    }
}

// No tomamos el control si el proceso o Windows ya tienen una política explícita.
const SPEED: u32 = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
pub fn state(h: HANDLE) -> Option<(u32, u32)> {
    let mut v = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ..Default::default()
    };
    unsafe {
        GetProcessInformation(
            h,
            ProcessPowerThrottling,
            (&mut v as *mut PROCESS_POWER_THROTTLING_STATE).cast(),
            size_of_val(&v) as u32,
        )
    }
    .ok()?;
    Some((v.ControlMask, v.StateMask))
}
pub fn automatic(h: HANDLE) -> bool {
    state(h) == Some((0, 0))
}
pub fn applied(h: HANDLE) -> Option<bool> {
    state(h).map(|x| x == (SPEED, SPEED))
}
pub fn set(h: HANDLE, enable: bool) -> bool {
    let mask = if enable { SPEED } else { 0 };
    let v = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: mask,
        StateMask: mask,
    };
    unsafe {
        SetProcessInformation(
            h,
            ProcessPowerThrottling,
            (&v as *const PROCESS_POWER_THROTTLING_STATE).cast(),
            size_of_val(&v) as u32,
        )
    }
    .is_ok()
}

#[derive(Default)]
struct Load {
    last: Option<Duration>,
    since: Option<Duration>,
    active: bool,
}
impl Load {
    fn update(&mut self, now: Duration, cpu: f64) {
        if self
            .last
            .is_some_and(|t| now.saturating_sub(t) > Duration::from_secs(7))
        {
            *self = Self::default();
        }
        self.last = Some(now);
        let (condition, dwell) = if self.active {
            (cpu < 1., 20)
        } else {
            (cpu >= 2., 30)
        };
        if !condition {
            self.since = None
        } else if now.saturating_sub(*self.since.get_or_insert(now)) >= Duration::from_secs(dwell) {
            self.active = !self.active;
            self.since = None;
        }
    }
}

#[derive(Default)]
pub struct Demand(HashMap<Id, Load>);
impl Demand {
    pub fn clear(&mut self) {
        self.0.clear()
    }
    pub fn ready(&self, id: Id) -> bool {
        self.0.get(&id).is_some_and(|v| v.active)
    }
    pub fn focus(&mut self, pid: u32, rows: &[Row]) {
        if self.0.is_empty() {
            return;
        }
        let Some(front) = rows.iter().find(|r| r.id.pid == pid) else {
            self.clear();
            return;
        };
        self.0
            .retain(|id, _| rows.iter().any(|r| r.id == *id && r.path != front.path));
    }
    pub fn sample(&mut self, now: Duration, store: &Store, rows: &[Row], pid: u32) {
        let Some(front) = rows.iter().find(|r| r.id.pid == pid) else {
            self.clear();
            return;
        };
        let mut old = std::mem::take(&mut self.0);
        for row in rows {
            if row.window
                && row.path != front.path
                && store.eco.contains(&row.path)
                && let Some(cpu) = row.cpu
            {
                let mut load = old.remove(&row.id).unwrap_or_default();
                load.update(now, cpu);
                self.0.insert(row.id, load);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn battery_only_when_certain() {
        for (ac, flag, expected) in [
            (1, 128, Source::Plugged),
            (0, 0, Source::Battery),
            (0, 1, Source::Battery),
            (0, 128, Source::Unknown),
            (0, 255, Source::Unknown),
            (255, 0, Source::Unknown),
            (0, 8, Source::Unknown),
        ] {
            assert_eq!(
                Source::decode(SYSTEM_POWER_STATUS {
                    ACLineStatus: ac,
                    BatteryFlag: flag,
                    ..Default::default()
                }),
                expected
            );
        }
        println!("Alimentación observada: {:?}", Source::read());
    }
    #[test]
    fn sustained_cpu_with_hysteresis() {
        let mut v = Load::default();
        let mut step = |t, cpu| {
            v.update(Duration::from_secs(t), cpu);
            v.active
        };
        for t in (0..30).step_by(5) {
            assert!(!step(t, 2.));
        }
        assert!(step(30, 2.));
        assert!(step(35, 1.));
        for t in (40..60).step_by(5) {
            assert!(step(t, 0.9));
        }
        assert!(!step(60, 0.9));
    }
    #[test]
    fn interruptions_cancel_demand() {
        let mut v = Load::default();
        for t in (0..30).step_by(5) {
            v.update(Duration::from_secs(t), 4.);
        }
        v.update(Duration::from_secs(30), 1.99);
        for t in (35..65).step_by(5) {
            v.update(Duration::from_secs(t), 4.);
        }
        assert!(!v.active);
        v.update(Duration::from_secs(80), 4.);
        assert!(!v.active);
    }
}
