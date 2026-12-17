use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{fs, io::{self, Write}, path::{Path, PathBuf}};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub schema_version: u32,
    pub protocol: String,
    pub client_exe: String,
    #[serde(default)]
    pub previous_registry_command: Option<String>,
    #[serde(default = "default_fast_flags")]
    pub fast_flags: Map<String, Value>,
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
fn default_fast_flags() -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("DFIntTaskSchedulerTargetFps".into(), Value::from(144));
    m
}

impl Config {
    pub fn defaults() -> Self {
        Self {
            schema_version: 1,
            protocol: "bloxxia-player".into(),
            client_exe: r"C:\Path\To\RobloxPlayerBeta.exe".into(),
            previous_registry_command: None,
            fast_flags: default_fast_flags(),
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
        for key in self.fast_flags.keys() {
            if key.is_empty() || key.chars().any(char::is_control) { return Err("fast_flags contains an invalid key".into()); }
        }
        Ok(())
    }
}

pub fn load_or_create(path: &Path) -> Result<Config, String> {
    let cfg = if path.exists() {
        let data = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
        serde_json::from_slice::<Config>(&data).map_err(|e| format!("parse {}: {e}", path.display()))?
    } else {
        let cfg = Config::defaults();
        save_atomic(path, &cfg).map_err(|e| format!("create {}: {e}", path.display()))?;
        cfg
    };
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

