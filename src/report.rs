use std::path::PathBuf;
use std::{env, fs, io};

use crate::types::system::SystemInfo;

pub fn write(info: &SystemInfo) -> io::Result<PathBuf> {
    let path = path();
    fs::write(&path, info.report())?;
    Ok(path)
}

fn path() -> PathBuf {
    env::var_os("HOME")
        .map_or_else(env::temp_dir, PathBuf::from)
        .join("aurora-center-report.txt")
}
