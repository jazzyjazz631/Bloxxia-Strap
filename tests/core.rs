use bloxxia_strap::{config::Config, patcher, settings};
use std::{fs, path::PathBuf};

fn scratch(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bloxxia-strap-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn mods_overlay_backup_and_restore_roundtrip() {
    let root = scratch("overlay");
    let client_dir = root.join("client");
    let mods = root.join("mods");
    fs::create_dir_all(client_dir.join("content")).unwrap();
    fs::create_dir_all(mods.join("content")).unwrap();
    fs::write(client_dir.join("Client.exe"), b"exe").unwrap();
    fs::write(client_dir.join("content/sky.png"), b"original").unwrap();
    fs::write(mods.join("content/sky.png"), b"modded").unwrap();
    fs::write(mods.join("new.txt"), b"new").unwrap();

    let mut cfg = Config::defaults();
    cfg.client_exe = client_dir.join("Client.exe").display().to_string();
    cfg.mods_dir = mods.display().to_string();
    let cfg_path = root.join("config.json");
    let logger = bloxxia_strap::logger::Logger::new(&root, false);

    assert_eq!(patcher::count_mod_files(&cfg, &cfg_path), 2);
    patcher::apply(&cfg, &cfg_path, &logger).unwrap();
    assert_eq!(fs::read(client_dir.join("content/sky.png")).unwrap(), b"modded");

    // A second apply must not overwrite the first-write backup with already-modded data.
    patcher::apply(&cfg, &cfg_path, &logger).unwrap();
    assert_eq!(patcher::restore_backups(&cfg, &cfg_path).unwrap(), 2);
    assert_eq!(fs::read(client_dir.join("content/sky.png")).unwrap(), b"original");
    assert!(!client_dir.join("new.txt").exists(), "files created by mods are removed on restore");
    assert_eq!(patcher::restore_backups(&cfg, &cfg_path).unwrap(), 1, "second restore only re-copies the backup");
    let _ = fs::remove_dir_all(root);
}

#[test]
fn restore_with_no_backups_is_a_noop() {
    let root = scratch("nobackup");
    fs::write(root.join("Client.exe"), b"x").unwrap();
    let mut cfg = Config::defaults();
    cfg.client_exe = root.join("Client.exe").display().to_string();
    assert_eq!(patcher::restore_backups(&cfg, &root.join("config.json")).unwrap(), 0);
    let _ = fs::remove_dir_all(root);
}

#[test]
fn logger_tail_and_clear() {
    let root = scratch("log");
    let l = bloxxia_strap::logger::Logger::new(&root, true);
    for i in 0..5 { l.info(&format!("line {i}")); }
    assert_eq!(l.tail(2).lines().count(), 2);
    assert!(l.tail(2).ends_with("line 4"));
    l.clear().unwrap();
    assert!(l.tail(10).is_empty());
    l.clear().unwrap(); // clearing a missing log is fine
    let _ = fs::remove_dir_all(root);
}

#[test]
fn client_detection_picks_newest_version() {
    let root = scratch("detect");
    for v in ["version-a", "version-b"] {
        let d = root.join("Bloxxia").join("Versions").join(v);
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join(settings::CLIENT_NAME), v).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    let found = settings::detect_client(&root).unwrap();
    assert!(found.to_string_lossy().contains("version-b"));
    assert!(settings::detect_client(&root.join("nope")).is_none());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn config_theme_accepts_supported_values_and_rejects_unknown_values() {
    let mut cfg = Config::defaults();
    for theme in ["light", "dark", "classic", "system"] {
        cfg.theme = theme.into();
        assert!(cfg.validate().is_ok(), "theme {theme} should validate");
    }
    cfg.theme = "neon".into();
    assert!(cfg.validate().is_err());
}
