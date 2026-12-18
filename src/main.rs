#![cfg_attr(windows, windows_subsystem = "windows")]
use bloxxia_strap::{config, launcher, logger, patcher, registry};
use std::{env, path::PathBuf, process};

const EX_USAGE: i32 = 64;
const EX_CONFIG: i32 = 78;
const EX_SOFTWARE: i32 = 70;

#[derive(Debug)]
enum Action {
    Run(Option<String>),
    Register,
    Unregister,
    RestoreMods,
    Settings,
}

fn main() {
    set_dpi_awareness();
    sys::attach_console();
    let exe = match env::current_exe() {
        Ok(p) => p,
        Err(e) => fail(EX_SOFTWARE, format!("cannot resolve executable path: {e}")),
    };
    let exe_dir = exe.parent().unwrap_or_else(|| std::path::Path::new("."));
    let mut args = env::args().skip(1).peekable();
    let mut config_path = exe_dir.join("config.json");
    let mut dry_run = false;
    let mut positional = Vec::new();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--config" => match args.next() {
                Some(p) => config_path = PathBuf::from(p),
                None => fail(EX_USAGE, "--config requires a path"),
            },
            "--dry-run" => dry_run = true,
            "--help" | "-h" => { print_help(); return; }
            "--version" | "-V" => { println!("bloxxia-strap {}", env!("CARGO_PKG_VERSION")); return; }
            "--settings" => positional.push(arg),
            "--open" => positional.push(arg),
            "--register" => positional.push(arg),
            "--unregister" => positional.push(arg),
            "--restore-mods" => positional.push(arg),
            s if s.starts_with('-') => fail(EX_USAGE, format!("unknown option: {s}")),
            _ => positional.push(arg),
        }
    }
    let action = match positional.as_slice() {
        [] => Action::Settings,
        [a] if a == "--settings" => Action::Settings,
        [a] if a == "--open" => Action::Run(None),
        [a] if a == "--register" => Action::Register,
        [a] if a == "--unregister" => Action::Unregister,
        [a] if a == "--restore-mods" => Action::RestoreMods,
        [uri] => Action::Run(Some(uri.clone())),
        _ => fail(EX_USAGE, "expected one URI or one management command"),
    };
    if dry_run && !matches!(&action, Action::Run(_)) { fail(EX_USAGE, "--dry-run requires a URI or --open"); }

    if matches!(&action, Action::Settings) {
        if dry_run { fail(EX_USAGE, "--dry-run needs a URI"); }
        if let Err(e) = launcher::open_settings(&exe, &config_path) {
            logger::Logger::new(exe_dir, true).error(&format!("settings error: {e}"));
            fail(EX_CONFIG, format!("settings: {e}"));
        }
        return;
    }

    let loaded = if dry_run && !config_path.exists() {
        let cfg = config::defaults_for_user();
        cfg.validate().map(|_| cfg).map_err(|e| e.to_string())
    } else {
        config::load_or_create(&config_path)
    };
    let mut cfg = match loaded {
        Ok(c) => c,
        Err(e) => {
            logger::Logger::new(exe_dir, true).error(&format!("configuration error: {e}"));
            fail(EX_CONFIG, format!("configuration error: {e}"));
        }
    };
    let logger = logger::Logger::new(exe_dir, cfg.log_enabled);
    match action {
        Action::Run(uri) => {
            let uri = uri.unwrap_or_default();
            if !uri.is_empty() && !uri.starts_with(&format!("{}://", cfg.protocol)) {
                fail(EX_USAGE, format!("expected a {}:// URI", cfg.protocol));
            }
            if dry_run {
                println!("client_exe={}", config::resolve_client(&cfg, &config_path).display());
                println!("route={}", if cfg.client_year < 2024 { "https://www.bloxxia.de/" } else { "configured Bloxxia launcher" });
                println!("launcher_exe={}", config::resolve_launcher(&cfg, &config_path).map(|p| p.display().to_string()).unwrap_or_else(|| "(not detected)".into()));
                println!("uri={}", launcher::redact_uri(&uri));
                return;
            }
            logger.info(&format!("launch requested: {}", launcher::redact_uri(&uri)));
            if cfg.client_year == 2024 {
                if let Err(e) = patcher::apply(&cfg, &config_path, &logger) {
                    logger.error(&format!("patch step failed: {e}"));
                    let _ = launcher::show_status(&exe, &config_path, &e);
                    fail(EX_SOFTWARE, e);
                }
            }
            if let Err(e) = launcher::launch(&cfg, &config_path, &uri, &logger) {
                logger.error(&format!("launch failed: {e}"));
                let _ = launcher::show_status(&exe, &config_path, &e);
                fail(EX_SOFTWARE, e);
            }
        }
        Action::Register => {
            if let Err(e) = registry::register(&mut cfg, &exe, &config_path) {
                logger.error(&format!("protocol registration failed: {e}"));
                fail(EX_SOFTWARE, e);
            }
            logger.info(&format!("registered protocol {}", cfg.protocol));
            println!("Registered {}.", cfg.protocol);
        }
        Action::Unregister => {
            if let Err(e) = registry::unregister(&mut cfg, &config_path) {
                logger.error(&format!("protocol removal failed: {e}"));
                fail(EX_SOFTWARE, e);
            }
            logger.info(&format!("unregistered protocol {}", cfg.protocol));
            println!("Unregistered {}.", cfg.protocol);
        }
        Action::RestoreMods => match patcher::restore_backups(&cfg, &config_path) {
            Ok(count) => { logger.info(&format!("restored {count} overlay file(s)")); println!("Restored {count} file(s)."); }
            Err(e) => { logger.error(&format!("overlay restore failed: {e}")); fail(EX_SOFTWARE, e); }
        },
        Action::Settings => unreachable!(),
    }
}

fn fail(code: i32, message: impl std::fmt::Display) -> ! {
    eprintln!("bloxxia-strap: {message}");
    process::exit(code)
}

fn print_help() {
    println!("bloxxia-strap - lightweight Bloxxia protocol wrapper\n\nUSAGE:\n  bloxxia-strap.exe [OPTIONS] <URI>\n  bloxxia-strap.exe [OPTIONS] --register | --unregister | --restore-mods\n  bloxxia-strap.exe [--config PATH] [--settings] (also: run with no arguments)\n\nOPTIONS:\n  --config <PATH>  Use an alternate config.json\n  --dry-run        Resolve and print launch target without changing files or launching\n  -h, --help       Show help\n  -V, --version    Show version\n\nThe default config.json and log are beside the executable.");
}

#[cfg(windows)]
fn set_dpi_awareness() {
    #[link(name = "user32")]
    unsafe extern "system" { fn SetProcessDpiAwarenessContext(value: isize) -> i32; }
    // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 is the pseudo-handle -4.
    unsafe { SetProcessDpiAwarenessContext(-4); }
}

#[cfg(not(windows))]
fn set_dpi_awareness() {}

/// Windows glue: this is a GUI-subsystem binary, so CLI output needs the parent console re-attached.
#[cfg(windows)]
mod sys {
    use windows_sys::Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE},
        Storage::FileSystem::{CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING},
        System::Console::{AttachConsole, GetStdHandle, SetStdHandle, ATTACH_PARENT_PROCESS, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE},
    };
    pub fn attach_console() {
        unsafe {
            if AttachConsole(ATTACH_PARENT_PROCESS) == 0 { return; }
            for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
                let cur = GetStdHandle(which);
                if cur.is_null() || cur == INVALID_HANDLE_VALUE {
                    let name: Vec<u16> = "CONOUT$\0".encode_utf16().collect();
                    let h = CreateFileW(name.as_ptr(), GENERIC_READ | GENERIC_WRITE, FILE_SHARE_READ | FILE_SHARE_WRITE, std::ptr::null(), OPEN_EXISTING, 0, std::ptr::null_mut());
                    if h != INVALID_HANDLE_VALUE { SetStdHandle(which, h); }
                }
            }
        }
    }
}

#[cfg(not(windows))]
mod sys {
    pub fn attach_console() {}
}
