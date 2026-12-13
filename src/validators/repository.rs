pub fn validate(kind_index: usize, address: &str) -> Result<(), &'static str> {
    let address = address.trim();

    if address.is_empty() {
        return Err("Alamat repositori wajib diisi.");
    }

    match kind_index {
        0 if !address.starts_with("ppa:") => Err("Alamat PPA harus diawali ppa:."),
        0 if !address.contains('/') => Err("Format PPA harus ppa:nama-pengguna/nama-ppa."),
        1 if !(address.starts_with("deb ") || address.starts_with("http")) => {
            Err("Masukkan baris apt atau alamat http.")
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::validate;

    #[test]
    fn rejects_empty_address() {
        assert_eq!(validate(0, "  "), Err("Alamat repositori wajib diisi."));
    }

    #[test]
    fn rejects_ppa_without_prefix() {
        assert_eq!(
            validate(0, "mozillateam/ppa"),
            Err("Alamat PPA harus diawali ppa:.")
        );
    }

    #[test]
    fn rejects_ppa_without_owner() {
        assert_eq!(
            validate(0, "ppa:mozillateam"),
            Err("Format PPA harus ppa:nama-pengguna/nama-ppa.")
        );
    }

    #[test]
    fn accepts_valid_ppa() {
        assert_eq!(validate(0, "ppa:mozillateam/ppa"), Ok(()));
    }

    #[test]
    fn accepts_apt_line_and_url() {
        assert_eq!(
            validate(1, "deb http://archive.ubuntu.com/ubuntu noble main"),
            Ok(())
        );
        assert_eq!(validate(1, "https://example.com/repo"), Ok(()));
    }

    #[test]
    fn rejects_apt_without_source() {
        assert_eq!(
            validate(1, "noble main"),
            Err("Masukkan baris apt atau alamat http.")
        );
    }
}
