use crate::{config::{self, Config}, logger::Logger};
use serde_json::{Map, Value};
use std::{fs, io, path::{Path, PathBuf}};

pub fn apply(cfg: &Config, config_path: &Path, logger: &Logger) -> Result<(), String> {
    let client = config::resolve_client(cfg, config_path);
    if !client.is_file() { return Err(format!("client executable does not exist: {}", client.display())); }
    let target_dir = client.parent().ok_or_else(|| "client executable has no parent directory".to_string())?;
    overlay_mods(cfg, config_path, target_dir, logger)?;
    write_fast_flags(cfg, target_dir, logger)
}

fn write_fast_flags(cfg: &Config, target: &Path, logger: &Logger) -> Result<(), String> {
    if cfg.fast_flags.is_empty() { return Ok(()); }
    let path = target.join("ClientAppSettings.json");
    let mut root: Map<String, Value> = if path.exists() {
        let bytes = fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        match serde_json::from_slice::<Value>(&bytes).map_err(|e| format!("parse {}: {e}", path.display()))? {
            Value::Object(m) => m,
            _ => return Err(format!("{} must contain a JSON object", path.display())),
        }
    } else { Map::new() };
    for (k, v) in &cfg.fast_flags { root.insert(k.clone(), v.clone()); }
    atomic_json(&path, &Value::Object(root)).map_err(|e| format!("write {}: {e}", path.display()))?;
    logger.info("updated ClientAppSettings.json");
    Ok(())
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
    for (from, rel) in files {
        let to = target.join(&rel);
        if cfg.backup_mods && to.is_file() {
            let backup = target.join(".bloxxia-strap-backup").join(&rel);
            if !backup.exists() {
                if let Some(parent) = backup.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
                fs::copy(&to, &backup).map_err(|e| format!("backup {}: {e}", to.display()))?;
            }
        }
        if let Some(parent) = to.parent() { fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
        fs::copy(&from, &to).map_err(|e| format!("overlay {}: {e}", to.display()))?;
    }
    if !files.is_empty() { logger.info(&format!("overlaid {} mod file(s)", files.len())); }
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
            out.push((p, rel));
        }
    }
    Ok(())
}

fn atomic_json(path: &Path, value: &Value) -> io::Result<()> {
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, serde_json::to_vec_pretty(value).map_err(io::Error::other)?)?;
    fs::rename(tmp, path)
}
