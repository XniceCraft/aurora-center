use std::fs;
use std::path::Path;
use std::time::Duration;

use gpui_kit::SharedString;
use sysinfo::Networks;

use crate::services::error::ServiceError;
use crate::services::process;
use crate::types::device::{DeviceKind, DevicePresence, DeviceStatus};

const READ_TIMEOUT: Duration = Duration::from_secs(4);
const WRITE_TIMEOUT: Duration = Duration::from_secs(30);

pub trait DeviceService: Send + Sync {
    fn read(&self) -> Result<Vec<DeviceStatus>, ServiceError>;
    fn test_audio(&self) -> Result<(), ServiceError>;
    fn recheck_printer(&self) -> Result<DeviceStatus, ServiceError>;
}

pub struct LinuxDeviceService;

impl DeviceService for LinuxDeviceService {
    fn read(&self) -> Result<Vec<DeviceStatus>, ServiceError> {
        Ok(vec![
            display_status(),
            audio_status(),
            camera_status(),
            network_status(),
            bluetooth_status(),
            printer_status(),
            usb_status(),
        ])
    }

    fn test_audio(&self) -> Result<(), ServiceError> {
        for player in ["paplay", "pw-play"] {
            for sound in [
                "/usr/share/sounds/freedesktop/stereo/complete.oga",
                "/usr/share/sounds/alsa/Front_Center.wav",
            ] {
                if Path::new(sound).exists()
                    && process::run_checked(player, &[sound], WRITE_TIMEOUT).is_ok()
                {
                    return Ok(());
                }
            }
        }
        Err(ServiceError::Unavailable("audio test".to_string()))
    }

    fn recheck_printer(&self) -> Result<DeviceStatus, ServiceError> {
        Ok(printer_status())
    }
}

fn display_status() -> DeviceStatus {
    let connected = display_modes();
    let (presence, description) = match connected.as_slice() {
        [] => (
            DevicePresence::Missing,
            "Tidak ada layar terdeteksi".to_string(),
        ),
        [mode] => (DevicePresence::Connected, format!("{mode} · 60 Hz")),
        modes => (
            DevicePresence::Connected,
            format!("{} layar · {}", modes.len(), modes.join(", ")),
        ),
    };

    device(
        DeviceKind::Display,
        "Layar utama",
        description,
        presence,
        None,
    )
}

fn display_modes() -> Vec<String> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };

    entries
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .file_name()
                .to_str()
                .is_some_and(|name| name.starts_with("card") && name.contains('-'))
        })
        .filter(|entry| {
            fs::read_to_string(entry.path().join("status"))
                .is_ok_and(|status| status.trim() == "connected")
        })
        .filter_map(|entry| {
            fs::read_to_string(entry.path().join("modes"))
                .ok()
                .and_then(|modes| modes.lines().next().map(str::to_string))
        })
        .collect()
}

fn audio_status() -> DeviceStatus {
    let output = process::run("pactl", &["info"], READ_TIMEOUT);
    let (presence, description) = match output {
        Ok(output) if output.success && output.stdout.contains("Server Name") => (
            DevicePresence::Connected,
            "Keluaran suara bawaan".to_string(),
        ),
        Ok(_) => (
            DevicePresence::Missing,
            "Server suara tidak berjalan".to_string(),
        ),
        Err(_) => (
            DevicePresence::Unsupported,
            "Pemeriksaan audio tidak tersedia".to_string(),
        ),
    };

    device(
        DeviceKind::Audio,
        "Speaker internal",
        description,
        presence,
        (presence == DevicePresence::Connected).then(|| "Tes suara".into()),
    )
}

fn camera_status() -> DeviceStatus {
    let count = fs::read_dir("/sys/class/video4linux")
        .map_or(0, |entries| entries.filter_map(Result::ok).count());
    if count == 0 {
        return device(
            DeviceKind::Camera,
            "Kamera",
            "Tidak ada kamera di perangkat ini".to_string(),
            DevicePresence::Unsupported,
            None,
        );
    }

    device(
        DeviceKind::Camera,
        "Kamera",
        format!("{count} perangkat video terdeteksi"),
        DevicePresence::Connected,
        None,
    )
}

fn network_status() -> DeviceStatus {
    let networks = Networks::new_with_refreshed_list();
    let interfaces = networks
        .iter()
        .filter(|(name, _)| name.as_str() != "lo")
        .map(|(name, _)| name.clone())
        .collect::<Vec<_>>();

    if interfaces.is_empty() {
        return device(
            DeviceKind::Network,
            "Kartu jaringan",
            "Tidak ada antarmuka jaringan".to_string(),
            DevicePresence::Unsupported,
            None,
        );
    }

    let up = interfaces
        .iter()
        .filter(|name| is_interface_up(name))
        .cloned()
        .collect::<Vec<_>>();

    let (presence, description) = if up.is_empty() {
        (DevicePresence::Missing, "Tidak terhubung".to_string())
    } else {
        (
            DevicePresence::Connected,
            format!("Terhubung · {}", up.join(", ")),
        )
    };

    device(
        DeviceKind::Network,
        "Kartu jaringan",
        description,
        presence,
        None,
    )
}

fn is_interface_up(name: &str) -> bool {
    fs::read_to_string(format!("/sys/class/net/{name}/operstate"))
        .is_ok_and(|state| state.trim() == "up")
}

fn bluetooth_status() -> DeviceStatus {
    let count = fs::read_dir("/sys/class/bluetooth")
        .map_or(0, |entries| entries.filter_map(Result::ok).count());
    if count == 0 {
        return device(
            DeviceKind::Bluetooth,
            "Bluetooth",
            "Tidak ada adaptor Bluetooth".to_string(),
            DevicePresence::Unsupported,
            None,
        );
    }

    device(
        DeviceKind::Bluetooth,
        "Bluetooth",
        "Adaptor nirkabel".to_string(),
        DevicePresence::Connected,
        None,
    )
}

fn printer_status() -> DeviceStatus {
    let output = process::run("lpstat", &["-p"], READ_TIMEOUT);
    let (presence, description) = match output {
        Ok(output) if output.success && !output.stdout.trim().is_empty() => {
            let count = output.stdout.lines().count();
            (
                DevicePresence::Connected,
                format!("{count} printer terpasang"),
            )
        }
        Ok(_) => (
            DevicePresence::Missing,
            "Belum ada printer terpasang".to_string(),
        ),
        Err(_) => (
            DevicePresence::Unsupported,
            "Pemeriksaan printer tidak tersedia".to_string(),
        ),
    };

    device(
        DeviceKind::Printer,
        "Printer",
        description,
        presence,
        Some("Cari lagi".into()),
    )
}

fn usb_status() -> DeviceStatus {
    let count = usb_devices();
    if count == 0 {
        return device(
            DeviceKind::Usb,
            "Port USB",
            "Tidak ada perangkat USB".to_string(),
            DevicePresence::Unsupported,
            None,
        );
    }

    device(
        DeviceKind::Usb,
        "Port USB",
        format!("{count} perangkat USB terhubung"),
        DevicePresence::Connected,
        None,
    )
}

fn usb_devices() -> usize {
    let Ok(entries) = fs::read_dir("/sys/bus/usb/devices") else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join("idVendor").exists())
        .count()
}

fn device(
    kind: DeviceKind,
    name: &str,
    description: String,
    presence: DevicePresence,
    action: Option<SharedString>,
) -> DeviceStatus {
    DeviceStatus {
        kind,
        name: name.into(),
        description: description.into(),
        presence,
        action,
    }
}

#[cfg(test)]
mod tests {
    use super::{device, is_interface_up};
    use crate::types::device::{DeviceKind, DevicePresence};

    #[test]
    fn builds_device_with_status() {
        let status = device(
            DeviceKind::Usb,
            "Port USB",
            "1 perangkat".to_string(),
            DevicePresence::Connected,
            None,
        );
        assert!(status.status().is_healthy());
    }

    #[test]
    fn unknown_interface_is_not_up() {
        assert!(!is_interface_up("aurora-center-missing"));
    }
}
