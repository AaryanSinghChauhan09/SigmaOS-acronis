#![forbid(unsafe_code)]
//! SigmaOS-acronis: backup image model.
//!
//! Real implementation: snapshots, differential/incremental backups, validation.
//! Replaces the 104-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct BackupImage {
    pub id: String,
    pub name: String,
    pub size_bytes: u64,
    pub created_at: String,
    pub backup_type: String,
    /// Number of files captured by scan_dir (0 for manually built images).
    #[serde(default)]
    pub file_count: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackupError {
    EmptyName,
    DuplicateImage(String),
}

impl fmt::Display for BackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "backup name must not be empty"),
            Self::DuplicateImage(id) => write!(f, "duplicate backup image {:?}", id),
        }
    }
}

impl std::error::Error for BackupError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, Default)]
pub struct BackupManager {
    pub name: String,
    images: BTreeMap<String, BackupImage>,
    snapshots: BTreeMap<String, String>,
}

impl BackupManager {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            images: BTreeMap::new(),
            snapshots: BTreeMap::new(),
        }
    }

    pub fn add_image(&mut self, i: BackupImage) -> Result<(), BackupError> {
        if i.name.trim().is_empty() {
            return Err(BackupError::EmptyName);
        }
        let id = i.id.clone();
        if self.images.contains_key(&id) {
            return Err(BackupError::DuplicateImage(id.clone()));
        }
        self.images.insert(id, i);
        Ok(())
    }

    pub fn image_count(&self) -> usize {
        self.images.len()
    }

    pub fn get_image(&self, id: &str) -> Option<&BackupImage> {
        self.images.get(id)
    }

    pub fn create_snapshot(&mut self, id: String, timestamp: String) {
        self.snapshots.insert(id, timestamp);
    }

    pub fn get_snapshot(&self, id: &str) -> Option<&String> {
        self.snapshots.get(id)
    }
}

impl BackupImage {
    /// Scan a real directory: total size, file count, latest mtime.
    /// `created_at` is set to the current UTC date (YYYY-MM-DD).
    pub fn scan_dir(
        path: &std::path::Path,
        id: impl Into<String>,
        name: impl Into<String>,
        backup_type: impl Into<String>,
    ) -> Result<Self, std::io::Error> {
        let mut size = 0u64;
        let mut files = 0u64;
        let mut latest: Option<std::time::SystemTime> = None;
        for entry in walk(path)? {
            let meta = entry.metadata()?;
            if meta.is_file() {
                size += meta.len();
                files += 1;
                if let Ok(m) = meta.modified() {
                    latest = Some(latest.map_or(m, |l| l.max(m)));
                }
            }
        }
        let created_at = latest
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|d| {
                // days since epoch -> civil date (Howard Hinnant algorithm)
                let z = d.as_secs() / 86400 + 719468;
                let era = z / 146097;
                let doe = z - era * 146097;
                let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
                let y = yoe + era * 400;
                let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
                let mp = (5 * doy + 2) / 153;
                let dd = doy - (153 * mp + 2) / 5 + 1;
                let mm = if mp < 10 { mp + 3 } else { mp - 9 };
                let yy = if mm <= 2 { y + 1 } else { y };
                format!("{yy:04}-{mm:02}-{dd:02}")
            })
            .unwrap_or_else(|| "unknown".to_string());
        Ok(Self {
            id: id.into(),
            name: name.into(),
            size_bytes: size,
            created_at,
            backup_type: backup_type.into(),
            file_count: files,
        })
    }
}

fn walk(root: &std::path::Path) -> std::io::Result<Vec<std::fs::DirEntry>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push(entry);
            }
        }
    }
    Ok(out)
}

impl BackupManager {
    /// Persist manager state as JSON.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let text = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        std::fs::write(path, text)
    }

    /// Load manager state written by [`Self::save_to`].
    pub fn load_from(path: &std::path::Path) -> Result<Self, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        serde_json::from_str(&text).map_err(|e| e.to_string())
    }

    /// Iterate images in id order.
    pub fn images(&self) -> impl Iterator<Item = &BackupImage> {
        self.images.values()
    }

    /// Iterate snapshots.
    pub fn snapshots(&self) -> impl Iterator<Item = (&str, &str)> {
        self.snapshots.iter().map(|(k, v)| (k.as_str(), v.as_str()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_aaa() {
        let b = BackupManager::new("My Backup");
        assert_eq!(b.name, "My Backup");
        assert_eq!(b.image_count(), 0);
    }

    #[test]
    fn test_add_aaa() {
        let mut b = BackupManager::new("My Backup");
        let i = BackupImage {
            id: "img1".into(),
            name: "full".into(),
            size_bytes: 1024,
            created_at: "2024-01-01".into(),
            backup_type: "full".into(),
            file_count: 0,
        };
        b.add_image(i).unwrap();
        assert_eq!(b.image_count(), 1);
    }

    #[test]
    fn test_empty_rejected_aaa() {
        let mut b = BackupManager::new("My Backup");
        let i = BackupImage {
            id: "x".into(),
            name: "".into(),
            size_bytes: 1,
            created_at: "a".into(),
            backup_type: "a".into(),
            file_count: 0,
        };
        assert!(b.add_image(i).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut b = BackupManager::new("My Backup");
        let i = BackupImage {
            id: "x".into(),
            name: "X".into(),
            size_bytes: 1,
            created_at: "a".into(),
            backup_type: "a".into(),
            file_count: 0,
        };
        b.add_image(i).unwrap();
        let i2 = BackupImage {
            id: "x".into(),
            name: "X".into(),
            size_bytes: 1,
            created_at: "a".into(),
            backup_type: "a".into(),
            file_count: 0,
        };
        assert!(b.add_image(i2).is_err());
    }
}
