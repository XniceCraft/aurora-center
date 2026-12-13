#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SecuritySettings {
    pub firewall: bool,
    pub auto_update: bool,
    pub auto_lock: bool,
}

impl SecuritySettings {
    pub const TOTAL: usize = 3;

    pub fn sample() -> Self {
        Self {
            firewall: true,
            auto_update: true,
            auto_lock: false,
        }
    }

    pub fn enabled_count(self) -> usize {
        [self.firewall, self.auto_update, self.auto_lock]
            .into_iter()
            .filter(|enabled| *enabled)
            .count()
    }

    pub fn all_enabled(self) -> bool {
        self.enabled_count() == Self::TOTAL
    }
}
