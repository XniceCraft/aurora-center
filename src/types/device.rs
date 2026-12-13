use gpui_kit::SharedString;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceKind {
    Display,
    Audio,
    Camera,
    Network,
    Bluetooth,
    Printer,
    Usb,
}

#[derive(Clone, Debug)]
pub struct DeviceStatus {
    pub kind: DeviceKind,
    pub name: SharedString,
    pub description: SharedString,
    pub detected: bool,
    pub action: Option<SharedString>,
}

impl DeviceStatus {
    pub fn status_label(&self) -> &'static str {
        if self.detected {
            "Terhubung"
        } else {
            "Tidak terdeteksi"
        }
    }
}

pub fn sample() -> Vec<DeviceStatus> {
    vec![
        DeviceStatus {
            kind: DeviceKind::Display,
            name: "Layar utama".into(),
            description: "1920 × 1080 · 60 Hz".into(),
            detected: true,
            action: None,
        },
        DeviceStatus {
            kind: DeviceKind::Audio,
            name: "Speaker internal".into(),
            description: "Keluaran suara bawaan".into(),
            detected: true,
            action: Some("Tes suara".into()),
        },
        DeviceStatus {
            kind: DeviceKind::Camera,
            name: "Kamera depan".into(),
            description: "1280 × 720".into(),
            detected: true,
            action: None,
        },
        DeviceStatus {
            kind: DeviceKind::Network,
            name: "Kartu jaringan".into(),
            description: "Wi-Fi dan Ethernet".into(),
            detected: true,
            action: None,
        },
        DeviceStatus {
            kind: DeviceKind::Bluetooth,
            name: "Bluetooth".into(),
            description: "Adaptor nirkabel".into(),
            detected: true,
            action: None,
        },
        DeviceStatus {
            kind: DeviceKind::Printer,
            name: "Printer".into(),
            description: "Belum ada printer terpasang".into(),
            detected: false,
            action: Some("Cari lagi".into()),
        },
        DeviceStatus {
            kind: DeviceKind::Usb,
            name: "Port USB".into(),
            description: "4 port tersedia".into(),
            detected: true,
            action: None,
        },
    ]
}

pub fn detected_count(devices: &[DeviceStatus]) -> usize {
    devices.iter().filter(|device| device.detected).count()
}
