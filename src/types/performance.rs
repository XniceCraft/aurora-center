use super::status::Status;

pub const TEMP_WARM_C: f32 = 70.0;
pub const TEMP_HOT_C: f32 = 85.0;
pub const USAGE_ATTENTION_RATIO: f32 = 0.75;
pub const USAGE_PROBLEM_RATIO: f32 = 0.90;

#[derive(Clone, Debug)]
pub struct PerformanceSnapshot {
    pub cpu_temp: Option<f32>,
    pub gpu_temp: Option<f32>,
    pub ram_used_gb: f32,
    pub ram_total_gb: f32,
    pub disk_used_gb: f32,
    pub disk_total_gb: f32,
}

impl PerformanceSnapshot {
    pub fn ram_ratio(&self) -> f32 {
        ratio(self.ram_used_gb, self.ram_total_gb)
    }

    pub fn disk_ratio(&self) -> f32 {
        ratio(self.disk_used_gb, self.disk_total_gb)
    }

    pub fn cpu_status(&self) -> Status {
        temperature_status(self.cpu_temp)
    }

    pub fn gpu_status(&self) -> Status {
        temperature_status(self.gpu_temp)
    }

    pub fn ram_status(&self) -> Status {
        usage_status(self.ram_ratio())
    }

    pub fn disk_status(&self) -> Status {
        usage_status(self.disk_ratio())
    }

    pub fn overall_status(&self) -> Status {
        [
            self.cpu_status(),
            self.gpu_status(),
            self.ram_status(),
            self.disk_status(),
        ]
        .into_iter()
        .filter(|status| *status != Status::Unavailable)
        .max_by_key(|status| severity(*status))
        .unwrap_or(Status::Unavailable)
    }

    pub fn hottest_temp(&self) -> Option<f32> {
        [self.cpu_temp, self.gpu_temp]
            .into_iter()
            .flatten()
            .reduce(f32::max)
    }
}

fn ratio(used: f32, total: f32) -> f32 {
    if total <= 0.0 {
        return 0.0;
    }
    used / total
}

fn severity(status: Status) -> u8 {
    match status {
        Status::Safe => 0,
        Status::Unavailable => 1,
        Status::Attention => 2,
        Status::Problem => 3,
    }
}

pub fn temperature_status(temp: Option<f32>) -> Status {
    match temp {
        None => Status::Unavailable,
        Some(temp) if temp >= TEMP_HOT_C => Status::Problem,
        Some(temp) if temp >= TEMP_WARM_C => Status::Attention,
        Some(_) => Status::Safe,
    }
}

pub fn usage_status(ratio: f32) -> Status {
    if ratio >= USAGE_PROBLEM_RATIO {
        Status::Problem
    } else if ratio >= USAGE_ATTENTION_RATIO {
        Status::Attention
    } else {
        Status::Safe
    }
}

pub fn sample() -> PerformanceSnapshot {
    PerformanceSnapshot {
        cpu_temp: Some(54.0),
        gpu_temp: None,
        ram_used_gb: 6.2,
        ram_total_gb: 16.0,
        disk_used_gb: 348.0,
        disk_total_gb: 512.0,
    }
}
