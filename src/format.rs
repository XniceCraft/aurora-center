fn decimal(value: f32, digits: usize) -> String {
    format!("{value:.digits$}").replace('.', ",")
}

#[allow(clippy::cast_precision_loss)]
pub fn gibibytes(bytes: u64) -> f32 {
    bytes as f32 / 1_073_741_824.0
}

#[allow(clippy::cast_precision_loss)]
pub fn mebibytes(bytes: u64) -> f32 {
    bytes as f32 / 1_048_576.0
}

pub fn gigabytes(gb: f32) -> String {
    format!("{} GB", decimal(gb, 0))
}

pub fn size(mb: f32) -> String {
    if mb >= 1024.0 {
        format!("{} GB", decimal(mb / 1024.0, 1))
    } else {
        format!("{} MB", decimal(mb, 0))
    }
}

pub fn percent(ratio: f32) -> String {
    format!("{}%", decimal(ratio * 100.0, 0))
}

#[cfg(test)]
mod tests {
    use super::{percent, size};

    #[test]
    fn formats_megabytes() {
        assert_eq!(size(850.0), "850 MB");
    }

    #[test]
    fn formats_gigabytes_with_indonesian_decimal() {
        assert_eq!(size(2457.6), "2,4 GB");
    }

    #[test]
    fn formats_percent() {
        assert_eq!(percent(0.756), "76%");
    }
}
