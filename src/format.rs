fn decimal(value: f32, digits: usize) -> String {
    format!("{value:.digits$}").replace('.', ",")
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

pub fn duration(seconds: u64) -> String {
    let minutes = seconds / 60;
    let rest = seconds % 60;

    match (minutes, rest) {
        (0, seconds) => format!("{seconds} dtk"),
        (minutes, 0) => format!("{minutes} mnt"),
        (minutes, seconds) => format!("{minutes} mnt {seconds} dtk"),
    }
}

#[cfg(test)]
mod tests {
    use super::{duration, percent, size};

    #[test]
    fn formats_megabytes() {
        assert_eq!(size(850.0), "850 MB");
    }

    #[test]
    fn formats_gigabytes_with_indonesian_decimal() {
        assert_eq!(size(2457.6), "2,4 GB");
    }

    #[test]
    fn formats_duration() {
        assert_eq!(duration(0), "0 dtk");
        assert_eq!(duration(60), "1 mnt");
        assert_eq!(duration(95), "1 mnt 35 dtk");
    }

    #[test]
    fn formats_percent() {
        assert_eq!(percent(0.756), "76%");
    }
}
