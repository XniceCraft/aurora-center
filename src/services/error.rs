use std::io;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ServiceError {
    #[error("io failure: {0}")]
    Io(#[from] io::Error),
    #[error("capability unavailable: {0}")]
    Unavailable(String),
    #[error("permission denied: {0}")]
    PermissionDenied(String),
    #[error("command failed: {0}")]
    CommandFailed(String),
    #[error("command timed out: {0}")]
    Timeout(String),
    #[error("data not found: {0}")]
    NotFound(String),
    #[error("another operation is running")]
    MutationBusy,
}

impl ServiceError {
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::Io(_) => "Berkas sistem tidak bisa dibaca",
            Self::Unavailable(_) => "Tidak tersedia di perangkat ini",
            Self::PermissionDenied(_) => "Izin diperlukan untuk mengubah pengaturan ini",
            Self::CommandFailed(_) => "Pemeriksaan gagal. Coba lagi",
            Self::Timeout(_) => "Pemeriksaan terlalu lama. Coba lagi",
            Self::NotFound(_) => "Data tidak ditemukan di perangkat ini",
            Self::MutationBusy => "Tunggu proses lain selesai",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ServiceError;

    #[test]
    fn every_error_has_user_text() {
        let errors = [
            ServiceError::Io(std::io::Error::other("io")),
            ServiceError::Unavailable(String::new()),
            ServiceError::PermissionDenied(String::new()),
            ServiceError::CommandFailed(String::new()),
            ServiceError::Timeout(String::new()),
            ServiceError::NotFound(String::new()),
            ServiceError::MutationBusy,
        ];

        for error in errors {
            assert_ne!(error.user_message(), "");
        }
    }
}
