use gpui_kit::SharedString;

pub const UNAVAILABLE: &str = "Tidak tersedia";

#[derive(Clone, Debug)]
pub struct SystemInfo {
    pub name: SharedString,
    pub version: SharedString,
    pub ubuntu_base: SharedString,
    pub software: SoftwareInfo,
    pub hardware: HardwareInfo,
}

#[derive(Clone, Debug)]
pub struct SoftwareInfo {
    pub operating_system: Option<SharedString>,
    pub plasma_version: Option<SharedString>,
    pub frameworks_version: Option<SharedString>,
    pub qt_version: Option<SharedString>,
    pub kernel: Option<SharedString>,
    pub window_system: Option<SharedString>,
}

#[derive(Clone, Debug)]
pub struct HardwareInfo {
    pub hostname: Option<SharedString>,
    pub processor: Option<SharedString>,
    pub memory: Option<SharedString>,
    pub graphics: Option<SharedString>,
    pub storage: Option<SharedString>,
    pub vendor: Option<SharedString>,
    pub model: Option<SharedString>,
}

impl SystemInfo {
    pub fn sample() -> Self {
        Self {
            name: "AuroraOS".into(),
            version: "1.0".into(),
            ubuntu_base: "Ubuntu 24.04 LTS".into(),
            software: SoftwareInfo {
                operating_system: Some("AuroraOS 1.0".into()),
                plasma_version: Some("6.1.5".into()),
                frameworks_version: Some("6.8.0".into()),
                qt_version: Some("6.8.1".into()),
                kernel: Some("6.8.0-45-generic".into()),
                window_system: Some("Wayland".into()),
            },
            hardware: HardwareInfo {
                hostname: Some("aurora-desktop".into()),
                processor: Some("AMD Ryzen 7 5800X".into()),
                memory: Some("32 GB".into()),
                graphics: Some("AMD Radeon RX 6700 XT".into()),
                storage: Some("1 TB NVMe".into()),
                vendor: Some("ASUS".into()),
                model: None,
            },
        }
    }

    pub fn report(&self) -> String {
        format!(
            "Aurora Center - Laporan Info Sistem\n\n\
             Utama\n\
             Nama: {}\n\
             Versi: {}\n\
             Basis Ubuntu: {}\n\n\
             Perangkat lunak\n\
             Sistem operasi: {}\n\
             Basis Ubuntu: {}\n\
             KDE Plasma: {}\n\
             KDE Frameworks: {}\n\
             Qt: {}\n\
             Kernel: {}\n\
             Sistem jendela: {}\n\n\
             Perangkat keras\n\
             Nama host: {}\n\
             Prosesor: {}\n\
             Memori: {}\n\
             Kartu grafis: {}\n\
             Penyimpanan: {}\n\
             Produsen: {}\n\
             Model perangkat: {}\n",
            self.name,
            self.version,
            self.ubuntu_base,
            show(self.software.operating_system.as_ref()),
            self.ubuntu_base,
            show(self.software.plasma_version.as_ref()),
            show(self.software.frameworks_version.as_ref()),
            show(self.software.qt_version.as_ref()),
            show(self.software.kernel.as_ref()),
            show(self.software.window_system.as_ref()),
            show(self.hardware.hostname.as_ref()),
            show(self.hardware.processor.as_ref()),
            show(self.hardware.memory.as_ref()),
            show(self.hardware.graphics.as_ref()),
            show(self.hardware.storage.as_ref()),
            show(self.hardware.vendor.as_ref()),
            show(self.hardware.model.as_ref()),
        )
    }
}

fn show(value: Option<&SharedString>) -> &str {
    value.map_or(UNAVAILABLE, SharedString::as_str)
}
