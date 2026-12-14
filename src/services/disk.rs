use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use walkdir::WalkDir;

use crate::services::error::ServiceError;
use crate::services::fs as system_fs;
use crate::services::privileged::PrivilegedService;
use crate::services::process;
use crate::types::disk::{
    CleanResult, CleanableCategory, CleanableItem, CleanupKind, DiskReport, DiskSegment, DiskUsage,
    SegmentKind,
};

const WRITE_TIMEOUT: Duration = Duration::from_secs(180);

pub trait DiskService: Send + Sync {
    fn read(&self) -> Result<DiskReport, ServiceError>;
    fn clean(&self, kinds: &[CleanupKind]) -> Result<CleanResult, ServiceError>;
}

pub struct LinuxDiskService {
    privileged: Arc<dyn PrivilegedService>,
}

impl LinuxDiskService {
    pub fn new(privileged: Arc<dyn PrivilegedService>) -> Self {
        Self { privileged }
    }
}

impl DiskService for LinuxDiskService {
    fn read(&self) -> Result<DiskReport, ServiceError> {
        let (total_bytes, used_bytes) = system_fs::root_usage_bytes()?;
        let home = home_dir();
        let cache_root = cache_dir();
        let documents = user_documents_size(&home);
        let cache = cache_size(&cache_root);
        let applications = directory_size(Path::new("/usr"))
            + directory_size(Path::new("/opt"))
            + directory_size(Path::new("/var/lib/flatpak"))
            + directory_size(Path::new("/var/lib/snapd"));
        let accounted = documents + cache + applications;
        let system = used_bytes.saturating_sub(accounted);
        let segments = [
            (SegmentKind::System, system),
            (SegmentKind::Documents, documents),
            (SegmentKind::Applications, applications),
            (SegmentKind::Cache, cache),
        ]
        .into_iter()
        .map(|(kind, bytes)| DiskSegment {
            kind,
            gb: crate::format::gibibytes(bytes),
        })
        .collect();

        Ok(DiskReport {
            usage: DiskUsage {
                total_gb: crate::format::gibibytes(total_bytes),
                used_gb: crate::format::gibibytes(used_bytes),
                segments,
            },
            cleanable: cleanable_categories(&home, &cache_root),
        })
    }

    fn clean(&self, kinds: &[CleanupKind]) -> Result<CleanResult, ServiceError> {
        let before = system_fs::root_usage_bytes().map_or(0, |(_, used)| used);
        let mut failed = Vec::new();

        for kind in kinds.iter().copied() {
            if !self.clean_one(kind) {
                failed.push(kind);
            }
        }

        let after = system_fs::root_usage_bytes().map_or(before, |(_, used)| used);
        Ok(CleanResult {
            freed_bytes: before.saturating_sub(after),
            failed,
        })
    }
}

impl LinuxDiskService {
    fn clean_one(&self, kind: CleanupKind) -> bool {
        match kind {
            CleanupKind::UserCache => remove_contents(&cache_dir(), &["thumbnails"]).is_ok(),
            CleanupKind::Thumbnails => {
                remove_contents(&cache_dir().join("thumbnails"), &[]).is_ok()
            }
            CleanupKind::Trash => empty_trash(),
            CleanupKind::PackageCache => self.privileged.clean_package_cache().is_ok(),
            CleanupKind::OldLogs => self.privileged.vacuum_journal().is_ok(),
        }
    }
}

fn cleanable_categories(home: &Path, cache_root: &Path) -> Vec<CleanableCategory> {
    let thumbnails = directory_size(&cache_root.join("thumbnails"));
    let user_cache = directory_size(cache_root).saturating_sub(thumbnails);
    let trash = directory_size(&home.join(".local/share/Trash"));
    let package_cache = directory_size(Path::new("/var/cache/apt/archives"));
    let logs = journal_size();

    [
        (CleanupKind::UserCache, user_cache),
        (CleanupKind::Thumbnails, thumbnails),
        (CleanupKind::Trash, trash),
        (CleanupKind::PackageCache, package_cache),
        (CleanupKind::OldLogs, logs),
    ]
    .into_iter()
    .filter(|(_, bytes)| *bytes > 0)
    .map(|(kind, bytes)| {
        let (items, item_count) = category_preview(kind);
        CleanableCategory {
            kind,
            name: kind.name().into(),
            description: kind.description().into(),
            size_mb: crate::format::mebibytes(bytes),
            items,
            item_count,
        }
    })
    .collect()
}

fn category_preview(kind: CleanupKind) -> (Vec<CleanableItem>, usize) {
    match kind {
        CleanupKind::UserCache => top_entries(&cache_dir(), &["thumbnails"]),
        CleanupKind::Thumbnails => top_entries(&cache_dir().join("thumbnails"), &[]),
        CleanupKind::Trash => top_entries(&home_dir().join(".local/share/Trash/files"), &[]),
        CleanupKind::PackageCache => {
            top_entries(Path::new("/var/cache/apt/archives"), &["lock", "partial"])
        }
        CleanupKind::OldLogs => top_entries(Path::new("/var/log/journal"), &[]),
    }
}

fn top_entries(path: &Path, skip: &[&str]) -> (Vec<CleanableItem>, usize) {
    const LIMIT: usize = 8;

    let Ok(entries) = fs::read_dir(path) else {
        return (Vec::new(), 0);
    };
    let mut entries = entries
        .filter_map(Result::ok)
        .filter(|entry| !skip.iter().any(|skip| entry.file_name() == *skip))
        .filter_map(|entry| {
            let metadata = fs::symlink_metadata(entry.path()).ok()?;
            let bytes = if metadata.is_dir() {
                directory_size(&entry.path())
            } else {
                metadata.len()
            };
            Some((entry.file_name().to_string_lossy().into_owned(), bytes))
        })
        .collect::<Vec<_>>();
    entries.sort_by_key(|left| std::cmp::Reverse(left.1));

    let item_count = entries.len();
    let items = entries
        .into_iter()
        .take(LIMIT)
        .map(|(name, bytes)| CleanableItem {
            name: name.into(),
            size_mb: crate::format::mebibytes(bytes),
        })
        .collect();
    (items, item_count)
}

fn journal_size() -> u64 {
    directory_size(Path::new("/var/log/journal"))
        .saturating_add(directory_size(Path::new("/run/log/journal")))
}

fn directory_size(path: &Path) -> u64 {
    WalkDir::new(path)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter_map(|entry| entry.metadata().ok())
        .filter(std::fs::Metadata::is_file)
        .map(|metadata| metadata.len())
        .sum()
}

fn cache_size(cache_root: &Path) -> u64 {
    directory_size(cache_root).saturating_add(directory_size(Path::new("/var/cache")))
}

fn user_documents_size(home: &Path) -> u64 {
    [
        "Documents",
        "Downloads",
        "Desktop",
        "Pictures",
        "Music",
        "Videos",
    ]
    .into_iter()
    .map(|name| directory_size(&home.join(name)))
    .sum()
}

fn home_dir() -> PathBuf {
    dirs::home_dir().unwrap_or_else(|| PathBuf::from("/tmp"))
}

fn cache_dir() -> PathBuf {
    dirs::cache_dir().unwrap_or_else(|| home_dir().join(".cache"))
}

fn remove_contents(path: &Path, skip: &[&str]) -> std::io::Result<()> {
    if !is_cleanup_target(path) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "cleanup target rejected",
        ));
    }

    remove_entries(path, skip)
}

fn remove_entries(path: &Path, skip: &[&str]) -> std::io::Result<()> {
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        if skip.iter().any(|skip| name == *skip) {
            continue;
        }
        let metadata = fs::symlink_metadata(entry.path())?;
        if metadata.file_type().is_symlink() {
            continue;
        }
        if metadata.is_dir() {
            fs::remove_dir_all(entry.path())?;
        } else {
            fs::remove_file(entry.path())?;
        }
    }
    Ok(())
}

fn is_cleanup_target(path: &Path) -> bool {
    if fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink()) {
        return false;
    }

    let cache = cache_dir();
    let trash = home_dir().join(".local/share/Trash");
    [
        cache.clone(),
        cache.join("thumbnails"),
        trash.join("files"),
        trash.join("info"),
    ]
    .iter()
    .any(|allowed| allowed == path)
}

fn empty_trash() -> bool {
    if process::run_checked("gio", &["trash", "--empty"], WRITE_TIMEOUT).is_ok() {
        return true;
    }

    let home = home_dir();
    let trash = home.join(".local/share/Trash");
    remove_contents(&trash.join("files"), &[]).is_ok()
        && remove_contents(&trash.join("info"), &[]).is_ok()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::{cache_dir, home_dir, remove_entries, top_entries};

    #[test]
    fn skips_symlinks_and_skipped_names() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("aurora-clean-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("keep"))?;
        fs::create_dir_all(root.join("remove"))?;
        fs::write(root.join("remove/file"), "x")?;
        fs::write(root.join("keep/file"), "x")?;
        #[cfg(unix)]
        std::os::unix::fs::symlink("/", root.join("link"))?;

        remove_entries(&root, &["keep"])?;

        assert!(root.join("keep").exists());
        assert!(!root.join("remove").exists());
        assert!(root.join("link").exists());
        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn preview_orders_by_size_and_skips_names() -> Result<(), Box<dyn std::error::Error>> {
        let root = std::env::temp_dir().join(format!("aurora-preview-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root)?;
        fs::write(root.join("small"), vec![0u8; 1])?;
        fs::write(root.join("large"), vec![0u8; 32])?;
        fs::write(root.join("skip"), vec![0u8; 64])?;

        let (items, item_count) = top_entries(&root, &["skip"]);
        assert_eq!(item_count, 2);
        assert_eq!(items[0].name.as_ref(), "large");
        assert_eq!(items[1].name.as_ref(), "small");

        fs::remove_dir_all(&root)?;
        Ok(())
    }

    #[test]
    fn rejects_unsafe_cleanup_targets() {
        let home = home_dir();
        assert!(!super::is_cleanup_target(std::path::Path::new("/")));
        assert!(!super::is_cleanup_target(&home));
        assert!(!super::is_cleanup_target(std::path::Path::new("/usr")));
        assert!(!super::is_cleanup_target(std::path::Path::new("/var")));
        assert!(!super::is_cleanup_target(&cache_dir().join("nested/cache")));
    }
}
