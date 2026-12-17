use std::{fs::{self, OpenOptions}, io::Write, path::Path, time::{SystemTime, UNIX_EPOCH}};

pub struct Logger { path: std::path::PathBuf, enabled: bool }

impl Logger {
    pub fn new(exe_dir: &Path, enabled: bool) -> Self { Self { path: exe_dir.join("bloxxia-strap.log"), enabled } }
    pub fn info(&self, message: &str) { self.write("INFO", message); }
    pub fn error(&self, message: &str) { self.write("ERROR", message); }
    fn write(&self, level: &str, message: &str) {
        if !self.enabled { return; }
        let ts = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        if let Some(parent) = self.path.parent() { let _ = fs::create_dir_all(parent); }
        if let Ok(mut f) = OpenOptions::new().create(true).append(true).open(&self.path) {
            let _ = writeln!(f, "{ts} {level} {message}");
        }
    }
}
