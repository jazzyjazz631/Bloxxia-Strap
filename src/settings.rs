//! Pure, platform-independent helpers used by the settings editor.
//! Nothing here touches the OS UI, so it is unit-tested on any host.
use std::{fs, path::{Path, PathBuf}, time::SystemTime};

pub const CLIENT_NAME: &str = "BloxxiaPlayerBeta.exe";
/// Current Bloxxia installs use this per-user launcher name. The older name
/// remains supported for installations that still ship it.
pub const LAUNCHER_NAME: &str = "Bloxxia.exe";
const LAUNCHER_NAMES: &[&str] = &["Bloxxia.exe", "BloxxiaLauncher.exe"];
const CLIENT_NAMES: &[&str] = &[
    "BloxxiaPlayerBeta.exe",
    "BloxxiaPlayer2024.exe",
    "BloxxiaPlayer2023.exe",
    "BloxxiaPlayer2022.exe",
    "RobloxPlayerBeta.exe",
];

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Installation {
    pub client_exe: Option<PathBuf>,
    pub launcher_exe: Option<PathBuf>,
}

/// Infer a supported release year from a Bloxxia-specific executable name or
/// the `Versions/version-*/<year>` install layout. Unknown custom paths remain
/// valid and return `None`.
pub fn infer_client_year(path: &Path) -> Option<u16> {
    let normalized = path.to_string_lossy().replace('\\', "/");
    let parts: Vec<&str> = normalized.trim_end_matches('/').split('/').collect();
    let file_name = parts.last()?.rsplit('/').next()?;
    let lower_name = file_name.to_ascii_lowercase();
    for year in [2022_u16, 2023, 2024] {
        if lower_name == format!("bloxxiaplayer{year}.exe") { return Some(year); }
    }
    if parts.len() < 3 { return None; }
    let year = parts[parts.len() - 2].parse::<u16>().ok()?;
    let version = parts[parts.len() - 3];
    if (2022..=2024).contains(&year) && version.to_ascii_lowercase().starts_with("version-") {
        Some(year)
    } else {
        None
    }
}

/// Split a command line the way a person expects: whitespace separated, double quotes group.
pub fn split_args(s: &str) -> Result<Vec<String>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() { i += 1; }
        if i == chars.len() { break; }
        let (mut arg, mut quoted, mut started) = (String::new(), false, false);
        while i < chars.len() {
            let mut slashes = 0;
            while i < chars.len() && chars[i] == '\\' { slashes += 1; i += 1; }
            if i < chars.len() && chars[i] == '"' {
                arg.extend(std::iter::repeat('\\').take(slashes / 2));
                started = true;
                if slashes % 2 == 1 {
                    arg.push('"');
                    i += 1;
                } else if quoted && i + 1 < chars.len() && chars[i + 1] == '"' {
                    arg.push('"');
                    i += 2;
                } else {
                    quoted = !quoted;
                    i += 1;
                }
                continue;
            }
            arg.extend(std::iter::repeat('\\').take(slashes));
            if i == chars.len() || (chars[i].is_whitespace() && !quoted) { break; }
            arg.push(chars[i]);
            started = true;
            i += 1;
        }
        if quoted { return Err("Launch arguments have an unclosed quote".into()); }
        if started { out.push(arg); }
        while i < chars.len() && chars[i].is_whitespace() { i += 1; }
    }
    Ok(out)
}

pub fn join_args(a: &[String]) -> String {
    a.iter().map(|x| quote_arg(x))
        .collect::<Vec<_>>().join(" ")
}

fn quote_arg(arg: &str) -> String {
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

/// `1700000000 INFO msg` -> `2023-11-14 22:13:20 UTC  INFO  msg` (UTC, no time-zone database needed).
pub fn format_log_line(line: &str) -> String {
    let mut it = line.splitn(3, ' ');
    match (it.next().and_then(|t| t.parse::<u64>().ok()), it.next(), it.next()) {
        (Some(ts), Some(level), Some(msg)) => format!("{}  {:<5}  {msg}", format_unix(ts), level),
        _ => line.to_owned(),
    }
}

pub fn format_unix(ts: u64) -> String {
    let (days, rem) = ((ts / 86_400) as i64, ts % 86_400);
    // Howard Hinnant's civil-from-days.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", rem / 3600, rem % 3600 / 60, rem % 60)
}

/// Find the newest Bloxxia player and launcher under the known per-user install folders.
/// Search is bounded to known Bloxxia roots and five directory levels. Symlinks are skipped.
pub fn detect_installation(local_app_data: &Path) -> Installation {
    let roots = [
        local_app_data.join("Bloxxia"),
        local_app_data.join("BloxxiaLauncher"),
        local_app_data.join("Programs").join("Bloxxia"),
    ];
    let mut players = Vec::new();
    let mut launchers = Vec::new();
    for root in roots.iter().filter(|p| p.is_dir()) {
        collect_named(root, 5, &mut players, &mut launchers);
    }
    Installation {
        client_exe: newest_player(players),
        launcher_exe: newest_launcher(launchers),
    }
}

pub fn detect_installation_from_environment() -> Installation {
    let mut found = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .map(|p| detect_installation(&p))
        .unwrap_or_default();
    for key in ["APPDATA", "USERPROFILE"] {
        let Some(root) = std::env::var_os(key).map(PathBuf::from) else { continue };
        let alternate = if key == "USERPROFILE" { root.join("AppData").join("Local") } else { root };
        let extra = detect_installation(&alternate);
        if found.client_exe.is_none() { found.client_exe = extra.client_exe; }
        if found.launcher_exe.is_none() { found.launcher_exe = extra.launcher_exe; }
    }
    found
}

/// Best-effort search for a Bloxxia player under the user's local application data folders.
pub fn detect_client(local_app_data: &Path) -> Option<PathBuf> {
    detect_installation(local_app_data).client_exe
}

fn collect_named(dir: &Path, depth: usize, players: &mut Vec<(usize, SystemTime, PathBuf)>, launchers: &mut Vec<(usize, SystemTime, PathBuf)>) {
    if depth == 0 { return; }
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_symlink() { continue; }
        if kind.is_dir() {
            collect_named(&path, depth - 1, players, launchers);
            continue;
        }
        if !kind.is_file() { continue; }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else { continue };
        let launcher_priority = LAUNCHER_NAMES.iter().position(|candidate| name.eq_ignore_ascii_case(candidate));
        let player_priority = CLIENT_NAMES.iter().position(|n| name.eq_ignore_ascii_case(n));
        let modified = entry.metadata().ok().and_then(|m| m.modified().ok()).unwrap_or(SystemTime::UNIX_EPOCH);
        if let Some(priority) = launcher_priority {
            launchers.push((priority, modified, path));
        } else if let Some(priority) = player_priority {
            players.push((priority, modified, path));
        }
    }
}

fn newest_launcher(items: Vec<(usize, SystemTime, PathBuf)>) -> Option<PathBuf> {
    items.into_iter().min_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2))).map(|(_, _, path)| path)
}

fn newest_player(items: Vec<(usize, SystemTime, PathBuf)>) -> Option<PathBuf> {
    // Prefer the Bloxxia-specific executable name, then the most recently updated file.
    items.into_iter().min_by(|a, b| a.0.cmp(&b.0).then_with(|| b.1.cmp(&a.1)).then_with(|| a.2.cmp(&b.2))).map(|(_, _, path)| path)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn args_roundtrip() {
        let a = split_args(r#"--a "two words" b"#).unwrap();
        assert_eq!(a, ["--a", "two words", "b"]);
        assert_eq!(split_args(&join_args(&a)).unwrap(), a);
        assert!(split_args("\"open").is_err());
        assert_eq!(split_args("   ").unwrap(), Vec::<String>::new());
    }
    #[test] fn dates() {
        assert_eq!(format_unix(0), "1970-01-01 00:00:00 UTC");
        assert_eq!(format_unix(1_700_000_000), "2023-11-14 22:13:20 UTC");
        assert!(format_log_line("1700000000 INFO hi").starts_with("2023-11-14 22:13:20 UTC  INFO "));
        assert_eq!(format_log_line("garbage"), "garbage");
    }
    #[test] fn detects_reported_bloxxia_exe_path() {
        let root = std::env::temp_dir().join(format!("bloxxia-launcher-detect-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("Bloxxia")).unwrap();
        let path = root.join("Bloxxia").join("Bloxxia.exe");
        fs::write(&path, b"placeholder").unwrap();
        assert_eq!(detect_installation(&root).launcher_exe, Some(path));
        let _ = fs::remove_dir_all(root);
    }
    #[test] fn infers_year_from_versioned_client_path() {
        assert_eq!(infer_client_year(Path::new(r"C:\Users\guy\AppData\Local\Bloxxia\Versions\version-abc123\2022\RobloxPlayerBeta.exe")), Some(2022));
        assert_eq!(infer_client_year(Path::new(r"C:\Users\guy\AppData\Local\Bloxxia\Versions\version-abc123\2023\BloxxiaPlayerBeta.exe")), Some(2023));
        assert_eq!(infer_client_year(Path::new(r"D:\Custom\BloxxiaPlayer2024.exe")), Some(2024));
        assert_eq!(infer_client_year(Path::new(r"C:\Games\Player.exe")), None);
    }
}
