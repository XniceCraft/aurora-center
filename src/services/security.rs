use std::sync::Arc;
use std::time::Duration;

use crate::services::error::ServiceError;
use crate::services::privileged::PrivilegedService;
use crate::services::process;
use crate::types::security::{SecuritySetting, SecuritySettings};

const READ_TIMEOUT: Duration = Duration::from_secs(3);
const WRITE_TIMEOUT: Duration = Duration::from_secs(120);

pub trait SecurityService: Send + Sync {
    fn read(&self) -> Result<SecuritySettings, ServiceError>;
    fn set_firewall(&self, enabled: bool) -> Result<(), ServiceError>;
    fn set_auto_lock(&self, enabled: bool) -> Result<(), ServiceError>;
}

pub struct LinuxSecurityService {
    privileged: Arc<dyn PrivilegedService>,
}

impl LinuxSecurityService {
    pub fn new(privileged: Arc<dyn PrivilegedService>) -> Self {
        Self { privileged }
    }
}

impl SecurityService for LinuxSecurityService {
    fn read(&self) -> Result<SecuritySettings, ServiceError> {
        Ok(SecuritySettings {
            firewall: firewall_setting(),
            auto_lock: auto_lock_setting(),
        })
    }

    fn set_firewall(&self, enabled: bool) -> Result<(), ServiceError> {
        self.privileged.set_firewall(enabled)
    }

    fn set_auto_lock(&self, enabled: bool) -> Result<(), ServiceError> {
        match desktop_family() {
            DesktopFamily::Kde => set_kde_auto_lock(enabled),
            DesktopFamily::Gnome => set_gsettings_auto_lock(enabled),
            DesktopFamily::Unknown => Err(ServiceError::Unavailable(
                "lock screen settings".to_string(),
            )),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DesktopFamily {
    Kde,
    Gnome,
    Unknown,
}

fn desktop_family() -> DesktopFamily {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| std::env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
        .to_lowercase();

    if desktop.contains("kde") || desktop.contains("plasma") {
        DesktopFamily::Kde
    } else if desktop.contains("gnome")
        || desktop.contains("cinnamon")
        || desktop.contains("mate")
        || desktop.contains("xfce")
    {
        DesktopFamily::Gnome
    } else {
        DesktopFamily::Unknown
    }
}

fn firewall_setting() -> SecuritySetting {
    if let Ok(output) = process::run("ufw", &["status", "verbose"], READ_TIMEOUT)
        && output.success
    {
        return parse_ufw_status(&output.stdout);
    }

    std::fs::read_to_string("/etc/ufw/ufw.conf")
        .ok()
        .and_then(|text| parse_ufw_config(&text))
        .unwrap_or(SecuritySetting::Unavailable)
}

fn parse_ufw_status(text: &str) -> SecuritySetting {
    if text.lines().any(|line| line.trim() == "Status: active") {
        SecuritySetting::Enabled
    } else if text.lines().any(|line| line.trim() == "Status: inactive") {
        SecuritySetting::Disabled
    } else {
        SecuritySetting::Unavailable
    }
}

fn parse_ufw_config(text: &str) -> Option<SecuritySetting> {
    text.lines()
        .find_map(|line| line.trim().strip_prefix("ENABLED="))
        .map(|value| match value.trim() {
            "yes" => SecuritySetting::Enabled,
            "no" => SecuritySetting::Disabled,
            _ => SecuritySetting::Unavailable,
        })
}

fn auto_lock_setting() -> SecuritySetting {
    match desktop_family() {
        DesktopFamily::Kde => kde_tool()
            .and_then(|tool| {
                process::run(
                    tool,
                    &[
                        "--file",
                        "kscreenlockerrc",
                        "--group",
                        "Daemon",
                        "--key",
                        "Autolock",
                    ],
                    READ_TIMEOUT,
                )
                .ok()
            })
            .filter(|output| output.success)
            .and_then(|output| parse_switch_value(&output.stdout))
            .unwrap_or(SecuritySetting::Unavailable),
        DesktopFamily::Gnome => gsettings_read(gsettings_schema()),
        DesktopFamily::Unknown => SecuritySetting::Unavailable,
    }
}

fn set_kde_auto_lock(enabled: bool) -> Result<(), ServiceError> {
    let tool = kde_write_tool()
        .ok_or_else(|| ServiceError::Unavailable("KDE screen locker configuration".to_string()))?;
    let value = if enabled { "true" } else { "false" };
    process::run_checked(
        tool,
        &[
            "--file",
            "kscreenlockerrc",
            "--group",
            "Daemon",
            "--key",
            "Autolock",
            value,
        ],
        WRITE_TIMEOUT,
    )?;
    Ok(())
}

fn set_gsettings_auto_lock(enabled: bool) -> Result<(), ServiceError> {
    let value = if enabled { "true" } else { "false" };
    process::run_checked(
        "gsettings",
        &["set", gsettings_schema(), "lock-enabled", value],
        WRITE_TIMEOUT,
    )?;
    Ok(())
}

fn kde_tool() -> Option<&'static str> {
    ["kreadconfig6", "kreadconfig5"]
        .into_iter()
        .find(|tool| process::run(tool, &["--version"], READ_TIMEOUT).is_ok())
}

fn kde_write_tool() -> Option<&'static str> {
    ["kwriteconfig6", "kwriteconfig5"]
        .into_iter()
        .find(|tool| process::run(tool, &["--version"], READ_TIMEOUT).is_ok())
}

fn gsettings_schema() -> &'static str {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    if desktop.to_lowercase().contains("cinnamon") {
        "org.cinnamon.desktop.screensaver"
    } else {
        "org.gnome.desktop.screensaver"
    }
}

fn gsettings_read(schema: &str) -> SecuritySetting {
    process::run("gsettings", &["get", schema, "lock-enabled"], READ_TIMEOUT)
        .ok()
        .filter(|output| output.success)
        .and_then(|output| parse_switch_value(&output.stdout))
        .unwrap_or(SecuritySetting::Unavailable)
}

fn parse_switch_value(text: &str) -> Option<SecuritySetting> {
    match text.trim().to_lowercase().as_str() {
        "true" | "1" | "yes" => Some(SecuritySetting::Enabled),
        "false" | "0" | "no" => Some(SecuritySetting::Disabled),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{parse_switch_value, parse_ufw_config, parse_ufw_status};
    use crate::types::security::SecuritySetting;

    #[test]
    fn parses_active_firewall() {
        assert_eq!(
            parse_ufw_status("Status: active\nLogging: on\n"),
            SecuritySetting::Enabled
        );
    }

    #[test]
    fn parses_inactive_firewall() {
        assert_eq!(
            parse_ufw_status("Status: inactive\n"),
            SecuritySetting::Disabled
        );
    }

    #[test]
    fn parses_ufw_config() {
        assert_eq!(
            parse_ufw_config("# comment\nENABLED=no\n"),
            Some(SecuritySetting::Disabled)
        );
    }

    #[test]
    fn parses_gsettings_values() {
        assert_eq!(parse_switch_value("true\n"), Some(SecuritySetting::Enabled));
        assert_eq!(
            parse_switch_value("false\n"),
            Some(SecuritySetting::Disabled)
        );
    }
}
