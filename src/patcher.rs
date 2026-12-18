use crate::{config::{self, Config}, logger::Logger};
use std::{fs, io, path::{Path, PathBuf}};

const BACKUP_DIR: &str = ".bloxxia-strap-backup";
const CREATED_LIST: &str = ".created";

pub fn apply(cfg: &Config, config_path: &Path, logger: &Logger) -> Result<(), String> {
    if count_mod_files(cfg, config_path) == 0 { return Ok(()); }
    let client = config::resolve_client(cfg, config_path);
    if !client.is_file() { return Err(format!("client executable does not exist: {}", client.display())); }
    let target_dir = client.parent().ok_or_else(|| "client executable has no parent directory".to_string())?;
    overlay_mods(cfg, config_path, target_dir, logger)
}

fn overlay_mods(cfg: &Config, config_path: &Path, target: &Path, logger: &Logger) -> Result<(), String> {
    let source = PathBuf::from(&cfg.mods_dir);
    let source = if source.is_absolute() { source } else { config_path.parent().unwrap_or_else(|| Path::new(".")).join(source) };
    if !source.is_dir() { return Ok(()); }
    let source_canon = fs::canonicalize(&source).map_err(|e| format!("resolve mods_dir: {e}"))?;
    let target_canon = fs::canonicalize(target).map_err(|e| format!("resolve client directory: {e}"))?;
    if source_canon == target_canon || target_canon.starts_with(&source_canon) || source_canon.starts_with(&target_canon) {
        return Err("mods_dir cannot contain the client directory".into());
    }
    let mut files = Vec::new();
    collect_files(&source, &source, &mut files).map_err(|e| format!("scan mods_dir: {e}"))?;
    for (from, rel) in &files {
        let to = target.join(rel);
        if cfg.backup_mods { backup_once(target, rel)?; }
        if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        fs::copy(from, &to).map_err(|e| format!("overlay {}: {e}", to.display()))?;
    }
    if !files.is_empty() { logger.info(&format!("overlaid {} mod file(s)", files.len())); }
    Ok(())
}

fn backup_once(target: &Path, rel: &Path) -> Result<(), String> {
    if rel.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err("backup path must stay inside the client directory".into());
    }
    let dest = target.join(rel);
    let backup_root = target.join(BACKUP_DIR);
    let created_path = backup_root.join(CREATED_LIST);
    let mut created: std::collections::BTreeSet<String> = fs::read_to_string(&created_path).unwrap_or_default()
        .lines().filter(|l| !l.is_empty()).map(str::to_owned).collect();
    let key = rel.to_string_lossy().replace('\\', "/");
    let changed = if !dest.exists() {
        created.insert(key)
    } else if created.contains(&key) {
        false
    } else if dest.is_file() {
        let backup = backup_root.join(rel);
        if backup.exists() { false } else {
            if let Some(parent) = backup.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
            fs::copy(&dest, &backup).map_err(|e| format!("backup {}: {e}", dest.display()))?;
            false
        }
    } else {
        return Err(format!("cannot back up non-file target {}", dest.display()));
    };
    if changed {
        fs::create_dir_all(&backup_root).map_err(|e| e.to_string())?;
        fs::write(&created_path, created.into_iter().collect::<Vec<_>>().join("\n"))
            .map_err(|e| format!("write {}: {e}", created_path.display()))?;
    }
    Ok(())
}

fn collect_files(root: &Path, dir: &Path, out: &mut Vec<(PathBuf, PathBuf)>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        if ty.is_symlink() { continue; }
        let p = entry.path();
        if ty.is_dir() { collect_files(root, &p, out)?; }
        else if ty.is_file() {
            let rel = p.strip_prefix(root).map_err(io::Error::other)?.to_path_buf();
            if rel.components().any(|c| matches!(c, std::path::Component::ParentDir | std::path::Component::RootDir | std::path::Component::Prefix(_))) { continue; }
            if rel.components().any(|c| c.as_os_str() == BACKUP_DIR) { continue; }
            out.push((p, rel));
        }
    }
    Ok(())
}


fn resolve_mods_dir(cfg: &Config, config_path: &Path) -> PathBuf {
    let p = PathBuf::from(&cfg.mods_dir);
    if p.is_absolute() { p } else { config_path.parent().unwrap_or_else(|| Path::new(".")).join(p) }
}

pub fn mods_path(cfg: &Config, config_path: &Path) -> PathBuf { resolve_mods_dir(cfg, config_path) }

/// Number of files in `mods_dir` that would be overlaid at the next launch.
pub fn count_mod_files(cfg: &Config, config_path: &Path) -> usize {
    let dir = resolve_mods_dir(cfg, config_path);
    let mut files = Vec::new();
    if dir.is_dir() && collect_files(&dir, &dir, &mut files).is_ok() { files.len() } else { 0 }
}

/// Put the client folder back the way it was: copy first-write backups over modded files and delete
/// files the overlay created. Returns how many files were restored or removed.
pub fn restore_backups(cfg: &Config, config_path: &Path) -> Result<usize, String> {
    let client = config::resolve_client(cfg, config_path);
    let target = client.parent().ok_or_else(|| "client executable has no parent directory".to_string())?;
    let backup_root = target.join(BACKUP_DIR);
    if !backup_root.is_dir() { return Ok(0); }
    let mut files = Vec::new();
    collect_files(&backup_root, &backup_root, &mut files).map_err(|e| format!("scan backups: {e}"))?;
    let mut done = 0;
    for (from, rel) in &files {
        if rel == Path::new(CREATED_LIST) { continue; }
        let to = target.join(rel);
        if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        fs::copy(from, &to).map_err(|e| format!("restore {}: {e}", to.display()))?;
        done += 1;
    }
    let created_path = backup_root.join(CREATED_LIST);
    if let Ok(list) = fs::read_to_string(&created_path) {
        for key in list.lines().filter(|l| !l.is_empty()) {
            let rel = Path::new(key);
            // Never follow a path that tries to leave the client folder.
            if rel.components().any(|c| !matches!(c, std::path::Component::Normal(_))) { continue; }
            if fs::remove_file(target.join(rel)).is_ok() { done += 1; }
        }
        let _ = fs::remove_file(&created_path);
    }
    Ok(done)
}
