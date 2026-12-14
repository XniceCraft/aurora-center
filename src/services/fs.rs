use sysinfo::Disks;

use crate::services::error::ServiceError;

pub fn root_usage_bytes() -> Result<(u64, u64), ServiceError> {
    let disks = Disks::new_with_refreshed_list();
    let disk = disks
        .iter()
        .find(|disk| disk.mount_point() == std::path::Path::new("/"))
        .or_else(|| disks.iter().max_by_key(|disk| disk.total_space()))
        .ok_or_else(|| ServiceError::NotFound("root filesystem".to_string()))?;

    let total = disk.total_space();
    let used = total.saturating_sub(disk.available_space());
    Ok((total, used))
}
