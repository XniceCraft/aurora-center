use gpui_kit::assets::IconName;
use gpui_kit::{AnyView, App, AppContext as _, Window};

use crate::pages::devices::DevicesPage;
use crate::pages::disk_cleaner::DiskCleanerPage;
use crate::pages::home::HomePage;
use crate::pages::performance::PerformancePage;
use crate::pages::security::SecurityPage;
use crate::pages::system_info::SystemInfoPage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Home,
    SystemInfo,
    Security,
    DiskCleaner,
    Performance,
    Devices,
}

impl Route {
    pub const ALL: [Self; 6] = [
        Self::Home,
        Self::SystemInfo,
        Self::Security,
        Self::DiskCleaner,
        Self::Performance,
        Self::Devices,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::SystemInfo => "system-info",
            Self::Security => "security",
            Self::DiskCleaner => "disk-cleaner",
            Self::Performance => "performance",
            Self::Devices => "devices",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Home => "Beranda",
            Self::SystemInfo => "Info Sistem",
            Self::Security => "Keamanan",
            Self::DiskCleaner => "Pembersih Disk",
            Self::Performance => "Suhu & Performa",
            Self::Devices => "Perangkat",
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Home => IconName::House,
            Self::SystemInfo => IconName::Info,
            Self::Security => IconName::Shield,
            Self::DiskCleaner => IconName::Database,
            Self::Performance => IconName::Thermometer,
            Self::Devices => IconName::Monitor,
        }
    }

    pub fn index(self) -> usize {
        match self {
            Self::Home => 0,
            Self::SystemInfo => 1,
            Self::Security => 2,
            Self::DiskCleaner => 3,
            Self::Performance => 4,
            Self::Devices => 5,
        }
    }

    pub fn create(self, window: &mut Window, cx: &mut App) -> AnyView {
        match self {
            Self::Home => cx.new(|cx| HomePage::new(window, cx)).into(),
            Self::SystemInfo => cx.new(|cx| SystemInfoPage::new(window, cx)).into(),
            Self::Security => cx.new(|cx| SecurityPage::new(window, cx)).into(),
            Self::DiskCleaner => cx.new(|cx| DiskCleanerPage::new(window, cx)).into(),
            Self::Performance => cx.new(|cx| PerformancePage::new(window, cx)).into(),
            Self::Devices => cx.new(|cx| DevicesPage::new(window, cx)).into(),
        }
    }
}
