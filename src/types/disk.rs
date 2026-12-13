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

pub fn usage_sample() -> DiskUsage {
    DiskUsage {
        total_gb: 512.0,
        used_gb: 348.0,
        segments: vec![
            DiskSegment {
                kind: SegmentKind::System,
                gb: 128.0,
            },
            DiskSegment {
                kind: SegmentKind::Documents,
                gb: 140.0,
            },
            DiskSegment {
                kind: SegmentKind::Applications,
                gb: 60.0,
            },
            DiskSegment {
                kind: SegmentKind::Cache,
                gb: 20.0,
            },
        ],
    }
}

#[derive(Clone, Debug)]
pub struct CleanableCategory {
    pub name: SharedString,
    pub description: SharedString,
    pub size_mb: f32,
    pub selected: bool,
}

pub fn cleanable_sample() -> Vec<CleanableCategory> {
    vec![
        CleanableCategory {
            name: "Cache aplikasi pengguna".into(),
            description: "Berkas sementara dari aplikasi yang Anda pakai.".into(),
            size_mb: 1200.0,
            selected: true,
        },
        CleanableCategory {
            name: "Gambar pratinjau".into(),
            description: "Thumbnail gambar dan video yang dibuat ulang otomatis.".into(),
            size_mb: 350.0,
            selected: true,
        },
        CleanableCategory {
            name: "Tempat sampah".into(),
            description: "Berkas yang sudah Anda hapus.".into(),
            size_mb: 850.0,
            selected: true,
        },
        CleanableCategory {
            name: "Cache paket sistem".into(),
            description: "Berkas unduhan paket yang tidak lagi dibutuhkan.".into(),
            size_mb: 1800.0,
            selected: false,
        },
        CleanableCategory {
            name: "Log sistem lama".into(),
            description: "Catatan sistem yang sudah tidak dipakai.".into(),
            size_mb: 240.0,
            selected: false,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::{cleanable_sample, usage_sample, DiskUsage};
    use crate::types::status::Status;

    fn usage(total_gb: f32, used_gb: f32) -> DiskUsage {
        DiskUsage {
            total_gb,
            used_gb,
            segments: Vec::new(),
        }
    }

    #[test]
    fn sample_has_free_space() {
        assert_eq!(usage_sample().status(), Status::Safe);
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
    fn cleanable_sample_has_five_categories() {
        assert_eq!(cleanable_sample().len(), 5);
    }
}
