use std::time::Duration;

use gpui_kit::SharedString;
use sysinfo::{Disks, System};

use crate::format;
use crate::services::error::ServiceError;
use crate::services::process;
use crate::types::system::{HardwareInfo, SoftwareInfo, SystemInfo, UNAVAILABLE};

const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);

pub trait SystemService: Send + Sync {
    fn read(&self) -> Result<SystemInfo, ServiceError>;
}

pub struct LinuxSystemService;

impl SystemService for LinuxSystemService {
    fn read(&self) -> Result<SystemInfo, ServiceError> {
        let system = System::new_all();
        let name = System::name().unwrap_or_else(|| "Linux".to_string());
        let version = System::os_version().unwrap_or_else(|| UNAVAILABLE.to_string());
        let long_version = System::long_os_version();
        let ubuntu_base = ubuntu_base(&name, long_version.as_deref());

        Ok(SystemInfo {
            name: name.into(),
            version: version.into(),
            ubuntu_base: ubuntu_base.into(),
            software: SoftwareInfo {
                operating_system: long_version.map(Into::into),
                plasma_version: command_version("plasmashell", &["--version"]),
                frameworks_version: command_version("kf6-config", &["--version"])
                    .or_else(|| command_version("kf5-config", &["--version"])),
                qt_version: command_version("qmake6", &["-query", "QT_VERSION"])
                    .or_else(|| command_version("qmake", &["-query", "QT_VERSION"])),
                kernel: System::kernel_version().map(Into::into),
                window_system: std::env::var("XDG_SESSION_TYPE")
                    .ok()
                    .filter(|value| !value.trim().is_empty())
                    .map(Into::into),
            },
            hardware: HardwareInfo {
                hostname: System::host_name().map(Into::into),
                processor: system
                    .cpus()
                    .first()
                    .map(|cpu| cpu.brand().trim().to_string())
                    .filter(|value| !value.is_empty())
                    .map(Into::into),
                memory: Some(format::gigabytes(format::gibibytes(system.total_memory())).into()),
                graphics: graphics(),
                storage: storage(),
                vendor: read_optional("/sys/class/dmi/id/sys_vendor")
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty())
                    .map(Into::into),
                model: read_optional("/sys/class/dmi/id/product_name")
                    .map(|value| value.trim().to_string())
                    .filter(|value| !value.is_empty() && value != "To Be Filled By O.E.M.")
                    .map(Into::into),
            },
        })
    }
}

fn ubuntu_base(name: &str, long_version: Option<&str>) -> String {
    let upstream = read_optional("/etc/upstream-release/lsb-release").and_then(|text| {
        text.lines()
            .find_map(|line| value_after_equals(line, "DISTRIB_DESCRIPTION"))
    });

    upstream
        .or_else(|| {
            name.to_lowercase()
                .contains("ubuntu")
                .then(|| long_version.map(str::to_string))
                .flatten()
        })
        .unwrap_or_else(|| UNAVAILABLE.to_string())
}

fn value_after_equals(line: &str, key: &str) -> Option<String> {
    let (name, value) = line.split_once('=')?;
    (name.trim() == key).then(|| value.trim_matches('"').to_string())
}

fn read_optional(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn command_version(program: &str, args: &[&str]) -> Option<SharedString> {
    let output = process::run(program, args, COMMAND_TIMEOUT).ok()?;
    let text = output.stdout.trim();
    if !output.success || text.is_empty() {
        return None;
    }
    Some(text.lines().next()?.trim().to_string().into())
}

fn graphics() -> Option<SharedString> {
    let output = process::run("lspci", &["-nn"], COMMAND_TIMEOUT).ok()?;
    let line = output.stdout.lines().find(|line| {
        line.contains("VGA compatible controller") || line.contains("3D controller")
    })?;
    let name = line.split_once("]: ").map_or(line, |(_, rest)| rest).trim();
    Some(name.to_string().into())
}

fn storage() -> Option<SharedString> {
    let disks = Disks::new_with_refreshed_list();
    let disk = disks
        .iter()
        .find(|disk| disk.mount_point() == std::path::Path::new("/"))
        .or_else(|| disks.iter().max_by_key(|disk| disk.total_space()))?;
    Some(format::gigabytes(format::gibibytes(disk.total_space())).into())
}

#[cfg(test)]
mod tests {
    use super::value_after_equals;

    #[test]
    fn parses_upstream_release_value() {
        let line = "DISTRIB_DESCRIPTION=\"Ubuntu 24.04.3 LTS\"";
        assert_eq!(
            value_after_equals(line, "DISTRIB_DESCRIPTION").as_deref(),
            Some("Ubuntu 24.04.3 LTS")
        );
    }
}
