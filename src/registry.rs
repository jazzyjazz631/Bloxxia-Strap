use crate::{config::{self, Config}, launcher};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status { NotRegistered, Registered, OtherHandler(String) }

#[cfg(windows)]
mod imp {
    use super::*;
    use std::io;
    use winreg::{enums::HKEY_CURRENT_USER, RegKey};

    fn protocol_path(protocol: &str) -> String { format!(r"Software\Classes\{}", protocol) }
    fn key_path(protocol: &str) -> String { format!(r"{}\shell\open\command", protocol_path(protocol)) }
    fn current_command(path: &str) -> io::Result<Option<String>> {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        match hkcu.open_subkey(path) {
            Ok(k) => match k.get_value::<String, _>("") {
                Ok(s) => Ok(Some(s)),
                Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(e),
            },
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }
    fn wrapper_command(exe: &Path) -> String {
        format!("{} \"%1\"", launcher::quote_windows_arg(&exe.to_string_lossy()))
    }
    pub fn status(cfg: &Config, exe: &Path) -> Status {
        match current_command(&key_path(&cfg.protocol)) {
            Ok(Some(c)) if c == wrapper_command(exe) => Status::Registered,
            Ok(Some(c)) => Status::OtherHandler(c),
            _ => Status::NotRegistered,
        }
    }
    pub fn register(cfg: &mut Config, exe: &Path, config_path: &Path) -> Result<(), String> {
        if cfg.previous_registry_protocol.as_deref().is_some_and(|p| p != cfg.protocol.as_str()) {
            return Err(format!("protocol {} has a saved registry backup; unregister it before registering {}", cfg.previous_registry_protocol.as_deref().unwrap_or_default(), cfg.protocol));
        }
        let p = key_path(&cfg.protocol);
        let existing = current_command(&p).map_err(|e| e.to_string())?;
        let own = wrapper_command(exe);
        if cfg.previous_registry_protocol.as_deref() == Some(cfg.protocol.as_str()) {
            if existing.as_deref() != Some(own.as_str()) && existing != cfg.previous_registry_command {
                return Err("the protocol handler changed after Bloxxia Strap registered it; unregister or inspect the current handler first".into());
            }
        } else {
            if cfg.previous_registry_command.is_some() && existing != cfg.previous_registry_command && existing.as_deref() != Some(own.as_str()) {
                return Err("the current handler differs from the saved handler; refusing to overwrite it".into());
            }
            if existing.as_deref() != Some(own.as_str()) { cfg.previous_registry_command = existing; }
            cfg.previous_registry_protocol = Some(cfg.protocol.clone());
            config::save_atomic(config_path, cfg).map_err(|e| e.to_string())?;
        }
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let (scheme, _) = hkcu.create_subkey(protocol_path(&cfg.protocol)).map_err(|e| e.to_string())?;
        scheme.set_value("URL Protocol", &"").map_err(|e| e.to_string())?;
        let (key, _) = hkcu.create_subkey(&p).map_err(|e| e.to_string())?;
        key.set_value("", &own).map_err(|e| e.to_string())?;
        config::save_atomic(config_path, cfg).map_err(|e| e.to_string())
    }
    pub fn unregister(cfg: &mut Config, config_path: &Path) -> Result<(), String> {
        if cfg.previous_registry_protocol.as_deref().is_some_and(|p| p != cfg.protocol.as_str()) {
            return Err("the saved registry backup belongs to a different protocol; refusing to restore it here".into());
        }
        let p = key_path(&cfg.protocol);
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let current = current_command(&p).map_err(|e| e.to_string())?;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let own = wrapper_command(&exe);
        if current.as_deref() != Some(own.as_str()) {
            return Err("the registered command changed after bloxxia-strap installed it; leaving it untouched".into());
        }
        match cfg.previous_registry_command.as_deref() {
            Some(previous) => {
                let key = hkcu.open_subkey_with_flags(&p, winreg::enums::KEY_WRITE).map_err(|e| e.to_string())?;
                key.set_value("", &previous).map_err(|e| e.to_string())?;
            }
            None => { hkcu.delete_subkey(&p).map_err(|e| e.to_string())?; }
        }
        cfg.previous_registry_command = None;
        cfg.previous_registry_protocol = None;
        config::save_atomic(config_path, cfg).map_err(|e| e.to_string())
    }
}

#[cfg(not(windows))]
mod imp {
    use super::*;
    pub fn status(_: &Config, _: &Path) -> Status { Status::NotRegistered }
    pub fn register(_: &mut Config, _: &Path, _: &Path) -> Result<(), String> { Err("protocol registration is available on Windows only".into()) }
    pub fn unregister(_: &mut Config, _: &Path) -> Result<(), String> { Err("protocol removal is available on Windows only".into()) }
}

pub use imp::{register, status, unregister};
