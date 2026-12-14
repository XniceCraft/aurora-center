use std::time::Duration;

use sysinfo::{Components, System};

use crate::services::error::ServiceError;
use crate::services::fs;
use crate::services::process;
use crate::types::performance::PerformanceSnapshot;

const COMMAND_TIMEOUT: Duration = Duration::from_secs(3);

pub trait PerformanceService: Send + Sync {
    fn read(&self) -> Result<PerformanceSnapshot, ServiceError>;
}

pub struct LinuxPerformanceService;

impl PerformanceService for LinuxPerformanceService {
    fn read(&self) -> Result<PerformanceSnapshot, ServiceError> {
        let system = System::new_all();
        let (disk_total, disk_used) = fs::root_usage_bytes()?;

        Ok(PerformanceSnapshot {
            cpu_temp: cpu_temperature(),
            gpu_temp: gpu_temperature(),
            ram_used_gb: crate::format::gibibytes(system.used_memory()),
            ram_total_gb: crate::format::gibibytes(system.total_memory()),
            disk_used_gb: crate::format::gibibytes(disk_used),
            disk_total_gb: crate::format::gibibytes(disk_total),
        })
    }
}

fn cpu_temperature() -> Option<f32> {
    Components::new_with_refreshed_list()
        .iter()
        .filter(|component| is_cpu_sensor(component.label()))
        .map(sysinfo::Component::temperature)
        .filter(|temperature| temperature.is_finite() && (0.0..=150.0).contains(temperature))
        .reduce(f32::max)
}

fn gpu_temperature() -> Option<f32> {
    let reading = Components::new_with_refreshed_list()
        .iter()
        .filter(|component| is_gpu_sensor(component.label()))
        .map(sysinfo::Component::temperature)
        .filter(|temperature| temperature.is_finite() && (0.0..=150.0).contains(temperature))
        .reduce(f32::max);

    reading.or_else(nvidia_temperature)
}

fn nvidia_temperature() -> Option<f32> {
    let output = process::run(
        "nvidia-smi",
        &[
            "--query-gpu=temperature.gpu",
            "--format=csv,noheader,nounits",
        ],
        COMMAND_TIMEOUT,
    )
    .ok()?;
    if !output.success {
        return None;
    }
    output
        .stdout
        .lines()
        .find_map(|line| line.trim().parse::<f32>().ok())
}

fn is_cpu_sensor(label: &str) -> bool {
    let label = label.to_lowercase();
    [
        "cpu",
        "coretemp",
        "core temp",
        "k10temp",
        "zenpower",
        "x86_pkg_temp",
        "soc",
    ]
    .iter()
    .any(|needle| label.contains(needle))
}

fn is_gpu_sensor(label: &str) -> bool {
    let label = label.to_lowercase();
    ["gpu", "amdgpu", "radeon", "nouveau", "i915"]
        .iter()
        .any(|needle| label.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::{is_cpu_sensor, is_gpu_sensor};

    #[test]
    fn recognizes_cpu_sensors() {
        assert!(is_cpu_sensor("k10temp"));
        assert!(is_cpu_sensor("Core Temp"));
        assert!(!is_cpu_sensor("amdgpu"));
    }

    #[test]
    fn recognizes_gpu_sensors() {
        assert!(is_gpu_sensor("amdgpu"));
        assert!(is_gpu_sensor("GPU core"));
        assert!(!is_gpu_sensor("k10temp"));
    }
}
