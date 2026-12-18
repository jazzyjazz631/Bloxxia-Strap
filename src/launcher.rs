use crate::{config::{self, Config}, logger::Logger};
use std::{path::Path, process::Command};

pub fn quote_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.chars().any(|c| c.is_whitespace() || c == '"') { return arg.to_owned(); }
    let mut out = String::from("\"");
    let mut slashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => slashes += 1,
            '"' => { out.push_str(&"\\".repeat(slashes * 2 + 1)); out.push('"'); slashes = 0; }
            _ => { out.push_str(&"\\".repeat(slashes)); slashes = 0; out.push(c); }
        }
    }
    out.push_str(&"\\".repeat(slashes * 2));
    out.push('"');
    out
}

pub fn redact_uri(uri: &str) -> String {
    match uri.find("://") { Some(i) => format!("{}://[redacted]", &uri[..i]), None => "[redacted URI]".into() }
}

pub fn launch(cfg: &Config, config_path: &Path, uri: &str, logger: &Logger) -> Result<(), String> {
    if cfg.client_year < 2024 {
        return open_website(logger);
    }
    let exe = match config::resolve_launcher(cfg, config_path) {
        Some(path) if path.is_file() => path,
        Some(path) => return Err(format!("Bloxxia launcher executable does not exist: {}", path.display())),
        None => {
            return Err("Bloxxia Launcher was not detected. Open Settings and use Detect or choose BloxxiaLauncher.exe.".into());
        }
    };
    let cwd = exe.parent().ok_or_else(|| "launcher executable has no parent directory".to_string())?;
    let mut cmd = Command::new(&exe);
    cmd.current_dir(cwd).args(&cfg.extra_args);
    if !uri.is_empty() { cmd.arg(uri); }
    logger.info(&format!("starting {} with {}", exe.display(), redact_uri(uri)));
    cmd.spawn().map(|_| ()).map_err(|e| format!("start {}: {e}", exe.display()))
}

pub fn open_settings(exe: &Path, config_path: &Path) -> Result<(), String> {
    let ui = exe.with_file_name("BloxxiaStrap.UI.exe");
    if !ui.is_file() { return Err(format!("settings UI not found: {}", ui.display())); }
    std::process::Command::new(&ui).arg("--config").arg(config_path).spawn()
        .map(|_| ()).map_err(|e| format!("start settings UI {}: {e}", ui.display()))
}

pub fn show_status(exe: &Path, config_path: &Path, message: &str) -> Result<(), String> {
    let ui = exe.with_file_name("BloxxiaStrap.UI.exe");
    if !ui.is_file() { return Err(format!("settings UI not found: {}", ui.display())); }
    std::process::Command::new(&ui).arg("--config").arg(config_path).arg("--status").arg(message).spawn()
        .map(|_| ()).map_err(|e| format!("start status window {}: {e}", ui.display()))
}

#[cfg(windows)]
fn open_website(logger: &Logger) -> Result<(), String> {
    use std::ptr::null_mut;
    use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};
    let verb: Vec<u16> = "open\0".encode_utf16().collect();
    let url: Vec<u16> = "https://www.bloxxia.de/\0".encode_utf16().collect();
    let result = unsafe { ShellExecuteW(null_mut(), verb.as_ptr(), url.as_ptr(), std::ptr::null(), std::ptr::null(), SW_SHOWNORMAL) };
    if result as isize <= 32 { return Err(format!("could not open bloxxia.de (ShellExecuteW returned {})", result as isize)); }
    logger.info("opened bloxxia.de for a web-based release");
    Ok(())
}

#[cfg(not(windows))]
fn open_website(_: &Logger) -> Result<(), String> { Err("opening the Bloxxia site is available on Windows only".into()) }
