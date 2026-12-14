#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecuritySetting {
    Enabled,
    Disabled,
    Unavailable,
}

impl SecuritySetting {
    pub fn is_enabled(self) -> bool {
        self == Self::Enabled
    }

    pub fn is_disabled(self) -> bool {
        self == Self::Disabled
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecuritySettings {
    pub firewall: SecuritySetting,
    pub auto_lock: SecuritySetting,
}

impl SecuritySettings {
    pub const TOTAL: usize = 2;

    pub fn enabled_count(self) -> usize {
        [self.firewall, self.auto_lock]
            .into_iter()
            .filter(|setting| setting.is_enabled())
            .count()
    }

    pub fn all_enabled(self) -> bool {
        self.enabled_count() == Self::TOTAL
    }
}
