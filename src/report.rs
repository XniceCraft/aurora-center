use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::SystemTime;

use crate::format;
use crate::types::device::DeviceStatus;
use crate::types::disk::{CleanResult, DiskReport};
use crate::types::performance::PerformanceSnapshot;
use crate::types::security::{SecuritySetting, SecuritySettings};
use crate::types::system::SystemInfo;

pub struct ReportData {
    pub system: SystemInfo,
    pub security: Option<SecuritySettings>,
    pub disk: Option<DiskReport>,
    pub performance: Option<PerformanceSnapshot>,
    pub devices: Option<Vec<DeviceStatus>>,
    pub generated_at: SystemTime,
}

pub fn build(data: &ReportData, last_clean: Option<&CleanResult>) -> String {
    let mut report = data.system.report();
    report.push_str("\nStatus Aurora Center\n");

    report.push_str("\nKeamanan\n");
    match data.security {
        Some(security) => {
            _ = writeln!(report, "Firewall: {}", security_setting(security.firewall));
            _ = writeln!(
                report,
                "Kunci layar otomatis: {}",
                security_setting(security.auto_lock)
            );
        }
        None => report.push_str("Tidak tersedia\n"),
    }

    report.push_str("\nPenyimpanan\n");
    match &data.disk {
        Some(disk) => {
            _ = writeln!(
                report,
                "Terpakai: {} dari {}",
                format::gigabytes(disk.usage.used_gb),
                format::gigabytes(disk.usage.total_gb)
            );
            _ = writeln!(report, "Sisa: {}", format::gigabytes(disk.usage.free_gb()));
            _ = writeln!(report, "Status: {}", disk.usage.status().label());
        }
        None => report.push_str("Tidak tersedia\n"),
    }

    report.push_str("\nSuhu dan performa\n");
    match &data.performance {
        Some(performance) => {
            _ = writeln!(report, "Suhu CPU: {}", temperature(performance.cpu_temp));
            _ = writeln!(report, "Suhu GPU: {}", temperature(performance.gpu_temp));
            _ = writeln!(
                report,
                "RAM: {} dari {}",
                format::gigabytes(performance.ram_used_gb),
                format::gigabytes(performance.ram_total_gb)
            );
            _ = writeln!(report, "Status: {}", performance.overall_status().label());
        }
        None => report.push_str("Tidak tersedia\n"),
    }

    report.push_str("\nPerangkat\n");
    match &data.devices {
        Some(devices) => {
            for device in devices {
                _ = writeln!(
                    report,
                    "{}: {} — {}",
                    device.name,
                    device.status_label(),
                    device.description
                );
            }
        }
        None => report.push_str("Tidak tersedia\n"),
    }

    if let Some(clean) = last_clean {
        report.push_str("\nPembersihan terakhir\n");
        _ = writeln!(
            report,
            "Dibebaskan: {}",
            format::size(format::mebibytes(clean.freed_bytes))
        );
    }

    _ = writeln!(
        report,
        "\nDibuat: {} detik sejak epoch",
        data.generated_at
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_secs())
    );
    report
}

pub fn write_text(text: &str) -> io::Result<PathBuf> {
    let path = path();
    fs::write(&path, text)?;
    Ok(path)
}

fn path() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(std::env::temp_dir)
        .join("aurora-center-report.txt")
}

fn security_setting(setting: SecuritySetting) -> &'static str {
    match setting {
        SecuritySetting::Enabled => "Aktif",
        SecuritySetting::Disabled => "Nonaktif",
        SecuritySetting::Unavailable => "Tidak tersedia",
    }
}

fn temperature(value: Option<f32>) -> String {
    value.map_or_else(
        || "Tidak tersedia".to_string(),
        |value| format!("{value:.0}°C"),
    )
}
