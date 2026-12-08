#![forbid(unsafe_code)]
//! SigmaOS-acronis — backup manager CLI.
//!
//! Commands:
//!   backup <dir> <name> [--type full|incremental]
//!   list | info <id> | snapshot <id> <timestamp> | stats
//! Store: --store PATH | $SIGMAOS_ACRONIS_STORE | $XDG_STATE_HOME/sigmaos/acronis.json

use sigmaos_acronis::{BackupImage, BackupManager};
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;
use std::time::{SystemTime, UNIX_EPOCH};

fn out(s: &str) {
    let _ = writeln!(std::io::stdout().lock(), "{s}");
}

fn store_path(args: &[String]) -> PathBuf {
    if let Some(i) = args.iter().position(|a| a == "--store") {
        if let Some(p) = args.get(i + 1) {
            return PathBuf::from(p);
        }
    }
    if let Ok(p) = std::env::var("SIGMAOS_ACRONIS_STORE") {
        return PathBuf::from(p);
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".local/state")
        });
    base.join("sigmaos").join("acronis.json")
}

fn load(args: &[String]) -> Result<BackupManager, String> {
    let p = store_path(args);
    if p.exists() {
        BackupManager::load_from(&p)
    } else {
        Ok(BackupManager::new("sigmaos-backups"))
    }
}

fn save(mgr: &BackupManager, args: &[String]) -> Result<(), String> {
    let p = store_path(args);
    if let Some(parent) = p.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    mgr.save_to(&p).map_err(|e| e.to_string())
}

fn positional(args: &[String]) -> Vec<String> {
    let mut pos = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--store" {
            it.next();
            continue;
        }
        if !a.starts_with('-') {
            pos.push(a.clone());
        }
    }
    pos
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let pos = positional(&args);
    if pos.is_empty() {
        eprintln!("usage: sigmaos-acronis backup|list|info|snapshot|stats ...");
        return ExitCode::from(2);
    }
    match pos[0].as_str() {
        "backup" => {
            if pos.len() < 3 {
                eprintln!("usage: sigmaos-acronis backup <dir> <name> [--type T]");
                return ExitCode::from(2);
            }
            let dir = PathBuf::from(&pos[1]);
            if !dir.is_dir() {
                eprintln!("error: {} is not a directory", dir.display());
                return ExitCode::FAILURE;
            }
            let btype = args
                .windows(2)
                .find(|w| w[0] == "--type")
                .map(|w| w[1].clone())
                .unwrap_or_else(|| "full".into());
            let id = format!(
                "img-{}",
                SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            );
            let image = match BackupImage::scan_dir(&dir, &id, &pos[2], &btype) {
                Ok(i) => i,
                Err(e) => {
                    eprintln!("error scanning {}: {e}", dir.display());
                    return ExitCode::FAILURE;
                }
            };
            let mut mgr = match load(&args) {
                Ok(m) => m,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            if let Err(e) = mgr.add_image(image.clone()) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            if let Err(e) = save(&mgr, &args) {
                eprintln!("error: {e}");
                return ExitCode::FAILURE;
            }
            out(&format!(
                "backup {} ({}): {} bytes, {} files, type {}",
                image.id, image.name, image.size_bytes, image.file_count, image.backup_type
            ));
            ExitCode::SUCCESS
        }
        "list" => match load(&args) {
            Ok(mgr) => {
                for img in mgr.images() {
                    out(&format!(
                        "{}\t{}\t{}B\t{}files\t{}\t{}",
                        img.id,
                        img.name,
                        img.size_bytes,
                        img.file_count,
                        img.backup_type,
                        img.created_at
                    ));
                }
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        "info" => {
            if pos.len() < 2 {
                eprintln!("usage: sigmaos-acronis info <id>");
                return ExitCode::from(2);
            }
            match load(&args).ok().and_then(|m| {
                m.get_image(&pos[1])
                    .map(|i| (i.clone(), m.snapshots().count()))
            }) {
                Some((img, snaps)) => {
                    out(&format!("id: {}", img.id));
                    out(&format!("name: {}", img.name));
                    out(&format!("size: {} bytes", img.size_bytes));
                    out(&format!("files: {}", img.file_count));
                    out(&format!("type: {}", img.backup_type));
                    out(&format!("created: {}", img.created_at));
                    out(&format!("snapshots in manager: {snaps}"));
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("no image {}", pos[1]);
                    ExitCode::FAILURE
                }
            }
        }
        "snapshot" => {
            if pos.len() < 3 {
                eprintln!("usage: sigmaos-acronis snapshot <id> <timestamp>");
                return ExitCode::from(2);
            }
            match load(&args) {
                Ok(mut mgr) => {
                    mgr.create_snapshot(pos[1].clone(), pos[2].clone());
                    match save(&mgr, &args) {
                        Ok(()) => {
                            out("snapshot recorded");
                            ExitCode::SUCCESS
                        }
                        Err(e) => {
                            eprintln!("error: {e}");
                            ExitCode::FAILURE
                        }
                    }
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        "stats" => match load(&args) {
            Ok(mgr) => {
                let total: u64 = mgr.images().map(|i| i.size_bytes).sum();
                out(&format!(
                    "images={} snapshots={} total_bytes={} store={}",
                    mgr.image_count(),
                    mgr.snapshots().count(),
                    total,
                    store_path(&args).display()
                ));
                ExitCode::SUCCESS
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
        _ => {
            eprintln!("unknown command: {}", pos[0]);
            ExitCode::from(2)
        }
    }
}
