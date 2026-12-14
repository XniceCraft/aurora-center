use std::sync::Arc;

pub mod devices;
pub mod disk;
pub mod error;
pub mod fs;
pub mod performance;
pub mod privileged;
pub mod process;
pub mod security;
pub mod system;

use self::devices::{DeviceService, LinuxDeviceService};
use self::disk::{DiskService, LinuxDiskService};
use self::performance::{LinuxPerformanceService, PerformanceService};
use self::privileged::{HelperClient, PrivilegedService};
use self::security::{LinuxSecurityService, SecurityService};
use self::system::{LinuxSystemService, SystemService};

pub struct Services {
    pub system: Arc<dyn SystemService>,
    pub security: Arc<dyn SecurityService>,
    pub disk: Arc<dyn DiskService>,
    pub performance: Arc<dyn PerformanceService>,
    pub devices: Arc<dyn DeviceService>,
}

impl Services {
    pub fn linux() -> Self {
        let privileged: Arc<dyn PrivilegedService> = Arc::new(HelperClient);
        Self {
            system: Arc::new(LinuxSystemService),
            security: Arc::new(LinuxSecurityService::new(privileged.clone())),
            disk: Arc::new(LinuxDiskService::new(privileged)),
            performance: Arc::new(LinuxPerformanceService),
            devices: Arc::new(LinuxDeviceService),
        }
    }
}
