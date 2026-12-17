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
    let client = config::resolve_client(cfg, config_path);
    if !client.is_file() { return Err(format!("client executable does not exist: {}", client.display())); }
    let cwd = client.parent().ok_or_else(|| "client executable has no parent directory".to_string())?;
    let mut cmd = Command::new(&client);
    cmd.current_dir(cwd).args(&cfg.extra_args).arg(uri);
    logger.info(&format!("starting {} with {}", client.display(), redact_uri(uri)));
    cmd.spawn().map(|_| ()).map_err(|e| format!("start {}: {e}", client.display()))
}
