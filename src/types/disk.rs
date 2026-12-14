use gpui_kit::SharedString;

use super::status::Status;

pub const LOW_SPACE_RATIO: f32 = 0.15;
pub const CRITICAL_SPACE_RATIO: f32 = 0.05;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SegmentKind {
    System,
    Documents,
    Applications,
    Cache,
}

impl SegmentKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::System => "Sistem",
            Self::Documents => "Dokumen dan berkas",
            Self::Applications => "Aplikasi",
            Self::Cache => "Cache",
        }
    }
}

#[derive(Clone, Debug)]
pub struct DiskSegment {
    pub kind: SegmentKind,
    pub gb: f32,
}

#[derive(Clone, Debug)]
pub struct DiskUsage {
    pub total_gb: f32,
    pub used_gb: f32,
    pub segments: Vec<DiskSegment>,
}

impl DiskUsage {
    pub fn free_gb(&self) -> f32 {
        (self.total_gb - self.used_gb).max(0.0)
    }

    pub fn free_ratio(&self) -> f32 {
        if self.total_gb <= 0.0 {
            return 0.0;
        }
        self.free_gb() / self.total_gb
    }

    pub fn status(&self) -> Status {
        if self.total_gb <= 0.0 {
            return Status::Unavailable;
        }

        let free = self.free_ratio();
        if free < CRITICAL_SPACE_RATIO {
            Status::Problem
        } else if free < LOW_SPACE_RATIO {
            Status::Attention
        } else {
            Status::Safe
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum CleanupKind {
    UserCache,
    Thumbnails,
    Trash,
    PackageCache,
    OldLogs,
}

impl CleanupKind {
    pub fn name(self) -> &'static str {
        match self {
            Self::UserCache => "Cache aplikasi pengguna",
            Self::Thumbnails => "Gambar pratinjau",
            Self::Trash => "Tempat sampah",
            Self::PackageCache => "Cache paket sistem",
            Self::OldLogs => "Log sistem lama",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            Self::UserCache => "Berkas sementara dari aplikasi yang Anda pakai.",
            Self::Thumbnails => "Thumbnail gambar dan video yang dibuat ulang otomatis.",
            Self::Trash => "Berkas yang sudah Anda hapus.",
            Self::PackageCache => "Berkas unduhan paket yang tidak lagi dibutuhkan.",
            Self::OldLogs => "Catatan sistem yang sudah tidak dipakai.",
        }
    }
}

#[derive(Clone, Debug)]
pub struct CleanableItem {
    pub name: SharedString,
    pub size_mb: f32,
}

#[derive(Clone, Debug)]
pub struct CleanableCategory {
    pub kind: CleanupKind,
    pub name: SharedString,
    pub description: SharedString,
    pub size_mb: f32,
    pub items: Vec<CleanableItem>,
    pub item_count: usize,
}

#[derive(Clone, Debug)]
pub struct DiskReport {
    pub usage: DiskUsage,
    pub cleanable: Vec<CleanableCategory>,
}

#[derive(Clone, Debug)]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub failed: Vec<CleanupKind>,
}

impl CleanableCategory {
    pub fn selected_total_mb(categories: &[Self], selected: &[CleanupKind]) -> f32 {
        categories
            .iter()
            .filter(|category| selected.contains(&category.kind))
            .map(|category| category.size_mb)
            .sum()
    }
}

#[cfg(test)]
mod tests {
    use super::{CleanupKind, DiskUsage};
    use crate::types::status::Status;

    fn usage(total_gb: f32, used_gb: f32) -> DiskUsage {
        DiskUsage {
            total_gb,
            used_gb,
            segments: Vec::new(),
        }
    }

    #[test]
    fn low_space_needs_attention() {
        assert_eq!(usage(100.0, 90.0).status(), Status::Attention);
    }

    #[test]
    fn critical_space_is_a_problem() {
        assert_eq!(usage(100.0, 97.0).status(), Status::Problem);
    }

    #[test]
    fn unknown_size_is_unavailable() {
        assert_eq!(usage(0.0, 0.0).status(), Status::Unavailable);
    }

    #[test]
    fn cleanup_kinds_have_stable_order() {
        let kinds = [
            CleanupKind::UserCache,
            CleanupKind::Thumbnails,
            CleanupKind::Trash,
            CleanupKind::PackageCache,
            CleanupKind::OldLogs,
        ];
        let mut sorted = kinds;
        sorted.sort();
        assert_eq!(sorted, kinds);
    }
}
