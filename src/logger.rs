use std::{fs::{self, File, OpenOptions}, io::{Read, Seek, SeekFrom, Write}, path::Path, time::{SystemTime, UNIX_EPOCH}};

pub struct Logger { path: std::path::PathBuf, enabled: bool }

impl Logger {
    pub fn new(exe_dir: &Path, enabled: bool) -> Self { Self { path: exe_dir.join("bloxxia-strap.log"), enabled } }
    pub fn path(&self) -> &Path { &self.path }
    /// Last `n` lines of the log, or an empty string when there is no log yet.
    pub fn tail(&self, n: usize) -> String {
        const MAX_BYTES: u64 = 512 * 1024;
        let Ok(mut file) = File::open(&self.path) else { return String::new() };
        let Ok(len) = file.metadata().map(|m| m.len()) else { return String::new() };
        let start = len.saturating_sub(MAX_BYTES);
        if file.seek(SeekFrom::Start(start)).is_err() { return String::new(); }
        let mut bytes = Vec::with_capacity((len - start) as usize);
        if file.read_to_end(&mut bytes).is_err() { return String::new(); }
        let mut text = String::from_utf8_lossy(&bytes).into_owned();
        if start > 0 { if let Some(i) = text.find('\n') { text.drain(..=i); } }
        let lines: Vec<&str> = text.lines().collect();
        lines[lines.len().saturating_sub(n)..].join("\n")
    }
    pub fn clear(&self) -> std::io::Result<()> {
        match fs::remove_file(&self.path) { Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e), _ => Ok(()) }
    }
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
