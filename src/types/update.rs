use std::time::Duration;

use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PackageSource {
    #[default]
    Apt,
    Flatpak,
}

impl PackageSource {
    pub fn label(self) -> &'static str {
        match self {
            Self::Apt => "apt",
            Self::Flatpak => "Flatpak",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpdateKind {
    Security,
    Normal,
}

impl UpdateKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Security => "Keamanan",
            Self::Normal => "Biasa",
        }
    }
}

#[derive(Clone, Debug)]
pub struct UpdateItem {
    pub package: SharedString,
    pub version: SharedString,
    pub source: PackageSource,
    pub kind: UpdateKind,
    pub size_mb: f32,
    pub selected: bool,
}

impl UpdateItem {
    pub fn estimated_seconds(&self) -> u64 {
        Duration::from_secs_f32(self.size_mb * 1.6 + 15.0).as_secs()
    }
}

#[cfg(test)]
mod tests {
    use super::{PackageSource, UpdateItem, UpdateKind};

    #[test]
    fn estimate_grows_with_package_size() {
        let item = UpdateItem {
            package: "contoh".into(),
            version: "1.0".into(),
            source: PackageSource::Apt,
            kind: UpdateKind::Normal,
            size_mb: 100.0,
            selected: true,
        };

        assert_eq!(item.estimated_seconds(), 175);
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdateFilter {
    #[default]
    All,
    Apt,
    Flatpak,
}

impl UpdateFilter {
    pub fn label(self) -> &'static str {
        match self {
            Self::All => "Semua",
            Self::Apt => "apt",
            Self::Flatpak => "Flatpak",
        }
    }

    pub fn matches(self, source: PackageSource) -> bool {
        match self {
            Self::All => true,
            Self::Apt => source == PackageSource::Apt,
            Self::Flatpak => source == PackageSource::Flatpak,
        }
    }
}

pub fn sample() -> Vec<UpdateItem> {
    vec![
        UpdateItem {
            package: "linux-image-generic".into(),
            version: "6.8.0-46.46".into(),
            source: PackageSource::Apt,
            kind: UpdateKind::Security,
            size_mb: 98.4,
            selected: true,
        },
        UpdateItem {
            package: "firefox".into(),
            version: "132.0.1".into(),
            source: PackageSource::Apt,
            kind: UpdateKind::Security,
            size_mb: 76.2,
            selected: true,
        },
        UpdateItem {
            package: "vlc".into(),
            version: "3.0.21".into(),
            source: PackageSource::Apt,
            kind: UpdateKind::Normal,
            size_mb: 42.8,
            selected: false,
        },
        UpdateItem {
            package: "org.gnome.Platform".into(),
            version: "47".into(),
            source: PackageSource::Flatpak,
            kind: UpdateKind::Normal,
            size_mb: 312.5,
            selected: false,
        },
        UpdateItem {
            package: "org.gimp.GIMP".into(),
            version: "2.10.38".into(),
            source: PackageSource::Flatpak,
            kind: UpdateKind::Security,
            size_mb: 128.0,
            selected: true,
        },
    ]
}
