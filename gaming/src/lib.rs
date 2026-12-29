//! Política pura de identificación y de sesión. No contiene actuadores.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Id {
    pub pid: u32,
    pub born: u64,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum Preference {
    Game,
    Exclude,
    #[default]
    Auto,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Game,
    Emulator,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Evidence {
    pub pref: Preference,
    pub excluded: bool,
    pub engine: bool,
    pub runtime: bool,
    pub platform: bool,
    pub manifest: bool,
    pub parent: bool,
    pub fullscreen: bool,
    pub large: bool,
    pub gpu: Option<f64>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Confidence {
    Excluded,
    Low,
    Medium,
    High,
    Manual,
}
impl Evidence {
    pub fn assess(&self) -> Confidence {
        use Confidence::*;
        match self.pref {
            Preference::Exclude => return Excluded,
            Preference::Game => return Manual,
            Preference::Auto => {}
        }
        if self.excluded {
            return Excluded;
        }
        let rendered = self.gpu.is_some_and(|g| g >= 5.);
        let origin = self.platform || self.manifest || self.parent;
        let visible = self.large || self.fullscreen;
        if visible
            && ((self.engine && (origin || self.runtime || rendered))
                || (self.runtime && (origin || rendered))
                || (self.fullscreen && rendered && origin)
                || (self.manifest && rendered))
        {
            return High;
        }
        if self.engine || self.runtime || (visible && origin) || self.fullscreen {
            Medium
        } else {
            Low
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Reposo,
    Posible,
    Confirmado,
    Activa,
    Fondo,
    Finalizada,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Event(pub Id, pub State);
#[derive(Default)]
pub struct Sessions {
    states: BTreeMap<Id, State>,
}
impl Sessions {
    pub fn get(&self, k: Id) -> Option<State> {
        self.states.get(&k).copied()
    }
    pub fn empty(&self) -> bool {
        self.states.is_empty()
    }
    pub fn focus(&mut self, current: Option<Id>) -> Vec<Event> {
        let mut events = vec![];
        self.states.retain(|k, s| {
            if Some(*k) != current {
                match *s {
                    State::Activa => {
                        *s = State::Fondo;
                        events.push(Event(*k, *s))
                    }
                    State::Posible => {
                        events.push(Event(*k, State::Reposo));
                        return false;
                    }
                    _ => {}
                }
            } else if *s == State::Fondo {
                *s = State::Activa;
                events.push(Event(*k, *s));
            }
            true
        });
        events
    }
    pub fn consider(&mut self, k: Id, c: Confidence) -> Vec<Event> {
        let mut events = self.focus(Some(k));
        if matches!(
            c,
            Confidence::High | Confidence::Medium | Confidence::Manual
        ) && !self.states.contains_key(&k)
            && self.states.len() < 16
        {
            self.states.insert(k, State::Posible);
            events.push(Event(k, State::Posible));
        }
        events
    }
    pub fn confirm(&mut self, k: Id, c: Confidence) -> Vec<Event> {
        if self.get(k) != Some(State::Posible) {
            return vec![];
        }
        if matches!(c, Confidence::High | Confidence::Manual) {
            self.states.insert(k, State::Activa);
            vec![Event(k, State::Confirmado), Event(k, State::Activa)]
        } else {
            self.states.remove(&k);
            vec![Event(k, State::Reposo)]
        }
    }
    pub fn end(&mut self, k: Id) -> Vec<Event> {
        match self.states.remove(&k) {
            Some(State::Posible) => vec![Event(k, State::Reposo)],
            Some(_) => vec![Event(k, State::Finalizada)],
            None => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const A: Id = Id { pid: 9, born: 1 };
    const B: Id = Id { pid: 10, born: 2 };
    fn active(s: &mut Sessions, id: Id) {
        s.consider(id, Confidence::High);
        assert_eq!(
            s.confirm(id, Confidence::High),
            vec![Event(id, State::Confirmado), Event(id, State::Activa)]
        );
    }
    #[test]
    fn multitask() {
        let mut s = Sessions::default();
        active(&mut s, A);
        assert_eq!(s.focus(None), [Event(A, State::Fondo)]);
        assert!(s.focus(None).is_empty());
        assert_eq!(s.focus(Some(A)), [Event(A, State::Activa)]);
        active(&mut s, B);
        assert_eq!(s.get(A), Some(State::Fondo));
        assert_eq!(s.end(A), [Event(A, State::Finalizada)]);
        assert_eq!(s.get(B), Some(State::Activa));
        s.end(B);
        assert!(s.empty());
    }
    #[test]
    fn restart() {
        let mut s = Sessions::default();
        active(&mut s, A);
        let next = Id { born: 10, ..A };
        active(&mut s, next);
        s.end(A);
        assert_eq!(s.get(next), Some(State::Activa));
    }
    #[test]
    fn transient() {
        let mut s = Sessions::default();
        s.consider(A, Confidence::High);
        s.focus(None);
        assert!(s.confirm(A, Confidence::High).is_empty());
        s.consider(B, Confidence::Medium);
        s.confirm(B, Confidence::Medium);
        assert!(s.empty());
    }
    #[test]
    fn fullscreen_is_insufficient() {
        let mut e = Evidence {
            fullscreen: true,
            gpu: Some(90.),
            ..Default::default()
        };
        assert_eq!(e.assess(), Confidence::Medium);
        e.engine = true;
        assert_eq!(e.assess(), Confidence::High);
        e.excluded = true;
        assert_eq!(e.assess(), Confidence::Excluded);
        e.pref = Preference::Game;
        assert_eq!(e.assess(), Confidence::Manual);
        e.pref = Preference::Exclude;
        assert_eq!(e.assess(), Confidence::Excluded)
    }
    #[test]
    fn standalone_and_store() {
        let e = Evidence {
            large: true,
            engine: true,
            runtime: true,
            ..Default::default()
        };
        assert_eq!(e.assess(), Confidence::High);
        let e = Evidence {
            large: true,
            manifest: true,
            engine: true,
            ..Default::default()
        };
        assert_eq!(e.assess(), Confidence::High);
        assert_eq!(
            Evidence {
                large: true,
                parent: true,
                ..Default::default()
            }
            .assess(),
            Confidence::Medium
        );
    }
}
