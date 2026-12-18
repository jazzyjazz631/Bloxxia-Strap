use serde::{Deserialize, Serialize};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub schema_version: u32,
    pub protocol: String,
    pub client_exe: String,
    #[serde(default = "default_client_year")]
    pub client_year: u16,
    #[serde(default = "yes")]
    pub custom_cursor: bool,
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default)]
    pub launcher_exe: Option<String>,
    #[serde(default)]
    pub previous_registry_command: Option<String>,
    #[serde(default)]
    pub previous_registry_protocol: Option<String>,
    #[serde(default = "default_mods_dir")]
    pub mods_dir: String,
    #[serde(default = "yes")]
    pub backup_mods: bool,
    #[serde(default = "yes")]
    pub log_enabled: bool,
    #[serde(default)]
    pub extra_args: Vec<String>,
}

fn yes() -> bool { true }
fn default_mods_dir() -> String { "mods".into() }
fn default_client_year() -> u16 { 2024 }
fn default_theme() -> String { "light".into() }

impl Config {
    pub fn defaults() -> Self {
        Self {
            schema_version: 1,
            protocol: "bloxxiaclient".into(),
            client_exe: r"C:\Path\To\BloxxiaPlayerBeta.exe".into(),
            client_year: 2024,
            custom_cursor: true,
            theme: default_theme(),
            launcher_exe: None,
            previous_registry_command: None,
            previous_registry_protocol: None,
            mods_dir: default_mods_dir(),
            backup_mods: true,
            log_enabled: true,
            extra_args: Vec::new(),
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.schema_version != 1 { return Err(format!("unsupported schema_version {}; expected 1", self.schema_version)); }
        if self.protocol.is_empty() || !self.protocol.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.')) {
            return Err("protocol must contain only ASCII letters, digits, '+', '-' or '.'".into());
        }
        if self.client_exe.trim().is_empty() { return Err("client_exe cannot be empty".into()); }
        if !(2022..=2024).contains(&self.client_year) { return Err("client_year must be 2022, 2023, or 2024".into()); }
        if let Some(path_year) = crate::settings::infer_client_year(Path::new(&self.client_exe)) {
            if path_year != self.client_year {
                return Err(format!("client_exe points to the {path_year} client, but client_year is {}", self.client_year));
            }
        }
        if !matches!(self.theme.as_str(), "light" | "dark" | "classic" | "system") { return Err("theme must be light, dark, classic, or system".into()); }
        if self.launcher_exe.as_ref().is_some_and(|p| p.trim().is_empty()) { return Err("launcher_exe must be empty or a file path".into()); }
        if self.previous_registry_protocol.as_ref().is_some_and(|p| p.is_empty()) { return Err("previous_registry_protocol cannot be empty".into()); }
        if self.previous_registry_protocol.as_deref().is_some_and(|p| p != self.protocol.as_str()) {
            return Err("unregister the saved protocol before changing the protocol scheme".into());
        }
        Ok(())
    }
}

pub fn defaults_for_user() -> Config {
    let mut cfg = Config::defaults();
    let found = crate::settings::detect_installation_from_environment();
    if let Some(client) = found.client_exe {
        if let Some(year) = crate::settings::infer_client_year(&client) { cfg.client_year = year; }
        cfg.client_exe = client.to_string_lossy().into_owned();
    }
    cfg.launcher_exe = found.launcher_exe.map(|p| p.to_string_lossy().into_owned());
    cfg
}

pub fn load_or_create(path: &Path) -> Result<Config, String> {
    let mut cfg = if path.exists() {
        let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        serde_json::from_slice::<Config>(&data).map_err(|e| format!("parse {}: {e}", path.display()))?
    } else {
        let cfg = defaults_for_user();
        save_atomic(path, &cfg).map_err(|e| format!("create {}: {e}", path.display()))?;
        cfg
    };
    if cfg.previous_registry_protocol.is_none() && cfg.previous_registry_command.is_some() {
        cfg.previous_registry_protocol = Some(cfg.protocol.clone());
        save_atomic(path, &cfg).map_err(|e| format!("migrate {}: {e}", path.display()))?;
    }
    cfg.validate()?;
    Ok(cfg)
}

pub fn save_atomic(path: &Path, cfg: &Config) -> io::Result<()> {
    cfg.validate().map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    fs::create_dir_all(parent)?;
    let tmp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(cfg).map_err(io::Error::other)?;
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(&bytes)?;
        f.sync_all()?;
    }
    fs::rename(tmp, path)
}

pub fn resolve_client(cfg: &Config, config_path: &Path) -> PathBuf {
    let p = PathBuf::from(&cfg.client_exe);
    if p.is_absolute() { p } else { config_path.parent().unwrap_or_else(|| Path::new(".")).join(p) }
}

pub fn resolve_launcher(cfg: &Config, config_path: &Path) -> Option<PathBuf> {
    cfg.launcher_exe.as_ref().map(|value| {
        let p = PathBuf::from(value);
        if p.is_absolute() { p } else { config_path.parent().unwrap_or_else(|| Path::new(".")).join(p) }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_a_player_path_from_another_year() {
        let mut cfg = Config::defaults();
        cfg.client_exe = r"C:\Users\guy\AppData\Local\Bloxxia\Versions\version-abc123\2023\RobloxPlayerBeta.exe".into();
        assert!(cfg.validate().unwrap_err().contains("points to the 2023 client"));
        cfg.client_year = 2023;
        assert!(cfg.validate().is_ok());
    }
}

