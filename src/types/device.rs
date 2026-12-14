use gpui_kit::SharedString;

use super::status::Status;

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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DevicePresence {
    Connected,
    Missing,
    Unsupported,
}

impl DevicePresence {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connected => "Terhubung",
            Self::Missing => "Tidak terdeteksi",
            Self::Unsupported => "Tidak tersedia",
        }
    }

    pub fn status(self) -> Status {
        match self {
            Self::Connected => Status::Safe,
            Self::Missing => Status::Attention,
            Self::Unsupported => Status::Unavailable,
        }
    }
}

#[derive(Clone, Debug)]
pub struct DeviceStatus {
    pub kind: DeviceKind,
    pub name: SharedString,
    pub description: SharedString,
    pub presence: DevicePresence,
    pub action: Option<SharedString>,
}

impl DeviceStatus {
    pub fn status(&self) -> Status {
        self.presence.status()
    }

    pub fn status_label(&self) -> &'static str {
        self.presence.label()
    }
}

pub fn overall_status(devices: &[DeviceStatus]) -> Status {
    devices
        .iter()
        .map(DeviceStatus::status)
        .filter(|status| *status != Status::Unavailable)
        .max_by_key(|status| status.severity())
        .unwrap_or(Status::Unavailable)
}

pub fn detected_count(devices: &[DeviceStatus]) -> usize {
    devices
        .iter()
        .filter(|device| device.presence == DevicePresence::Connected)
        .count()
}

#[cfg(test)]
mod tests {
    use super::{DeviceKind, DevicePresence, DeviceStatus, overall_status};
    use crate::types::status::Status;

    fn device(presence: DevicePresence) -> DeviceStatus {
        DeviceStatus {
            kind: DeviceKind::Usb,
            name: "Perangkat".into(),
            description: "Uji".into(),
            presence,
            action: None,
        }
    }

    #[test]
    fn missing_device_needs_attention() {
        assert_eq!(
            overall_status(&[device(DevicePresence::Missing)]),
            Status::Attention
        );
    }

    #[test]
    fn unsupported_devices_are_ignored() {
        assert_eq!(
            overall_status(&[
                device(DevicePresence::Connected),
                device(DevicePresence::Unsupported),
            ]),
            Status::Safe
        );
    }

    #[test]
    fn all_unsupported_is_unavailable() {
        assert_eq!(
            overall_status(&[device(DevicePresence::Unsupported)]),
            Status::Unavailable
        );
    }
}
