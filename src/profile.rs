//! Los perfiles restringen permisos. Ninguna regla puede concederlos.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    #[default]
    Balanced,
    Saving,
    Performance,
    Custom,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Preference {
    #[default]
    Normal,
    Protect,
    Memory,
    Early,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    Normal,
    Early,
}

impl Trigger {
    pub fn threshold(self) -> (f64, u64) {
        match self {
            Self::Normal => (2., 30),
            Self::Early => (1.5, 10),
        }
    }
}
impl Preference {
    pub const ALL: [Self; 4] = [Self::Normal, Self::Protect, Self::Memory, Self::Early];
    pub fn label(self) -> &'static str {
        match self {
            Self::Normal => "Normal",
            Self::Protect => "Proteger",
            Self::Memory => "Solo RAM",
            Self::Early => "Ahorro",
        }
    }
    pub fn explanation(self) -> &'static str {
        match self {
            Self::Normal => "Normal · RAM y EcoQoS desde 2 % durante 30 s",
            Self::Protect => "Proteger · sin cambios de RAM ni CPU",
            Self::Memory => "Solo RAM · no usar EcoQoS",
            Self::Early => "Ahorro · RAM y EcoQoS desde 1,5 % durante 10 s",
        }
    }
}
impl Profile {
    pub const ALL: [Self; 4] = [
        Self::Balanced,
        Self::Saving,
        Self::Performance,
        Self::Custom,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Balanced => "Equilibrado",
            Self::Saving => "Ahorro",
            Self::Performance => "Rendimiento",
            Self::Custom => "Personalizado",
        }
    }
    pub fn description(self) -> &'static str {
        match self {
            Self::Balanced => "RAM y hasta un proceso EcoQoS (2 % durante 30 s)",
            Self::Saving => "RAM y todos los elegibles (1,5 % durante 10 s)",
            Self::Performance => "Solo monitorización, sin cambios de RAM ni CPU",
            Self::Custom => "Una regla por ruta en Autorizadas",
        }
    }
    pub fn memory(self, pref: Preference) -> bool {
        self != Self::Performance && !(self == Self::Custom && pref == Preference::Protect)
    }
    pub fn trigger(self, pref: Preference) -> Option<Trigger> {
        match self {
            Self::Balanced => Some(Trigger::Normal),
            Self::Saving => Some(Trigger::Early),
            Self::Performance => None,
            Self::Custom => match pref {
                Preference::Normal => Some(Trigger::Normal),
                Preference::Early => Some(Trigger::Early),
                Preference::Protect | Preference::Memory => None,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn protection_and_memory_rules() {
        for pref in Preference::ALL {
            assert!(!Profile::Performance.memory(pref));
            assert_eq!(Profile::Performance.trigger(pref), None);
        }
        assert!(!Profile::Custom.memory(Preference::Protect));
        assert!(Profile::Custom.memory(Preference::Memory));
        assert_eq!(Profile::Custom.trigger(Preference::Protect), None);
        assert_eq!(Profile::Custom.trigger(Preference::Memory), None);
        assert_eq!(
            Profile::Custom.trigger(Preference::Early),
            Some(Trigger::Early)
        );
        assert_eq!(
            Profile::Balanced.trigger(Preference::Early),
            Some(Trigger::Normal)
        );
    }
}
