use bloxxia_strap::{config, launcher, logger, patcher, registry};
use std::{env, path::PathBuf, process};

const EX_USAGE: i32 = 64;
const EX_CONFIG: i32 = 78;
const EX_SOFTWARE: i32 = 70;

#[derive(Debug)]
enum Action {
    Run(String),
    Register,
    Unregister,
    Help,
    Version,
}

fn main() {
    set_dpi_awareness();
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
            "--register" => positional.push(arg),
            "--unregister" => positional.push(arg),
            s if s.starts_with('-') => fail(EX_USAGE, format!("unknown option: {s}")),
            _ => positional.push(arg),
        }
    }
    let action = match positional.as_slice() {
        [] => fail(EX_USAGE, "no URI supplied"),
        [a] if a == "--register" => Action::Register,
        [a] if a == "--unregister" => Action::Unregister,
        [uri] => Action::Run(uri.clone()),
        _ => fail(EX_USAGE, "expected one URI or one management command"),
    };

    let loaded = if dry_run && !config_path.exists() {
        let cfg = config::Config::defaults();
        cfg.validate().map(|_| cfg).map_err(|e| e.to_string())
    } else {
        config::load_or_create(&config_path)
    };
    let mut cfg = match loaded {
        Ok(c) => c,
        Err(e) => fail(EX_CONFIG, format!("configuration error: {e}")),
    };
    let logger = logger::Logger::new(exe_dir, cfg.log_enabled);
    match action {
        Action::Run(uri) => {
            if !uri.starts_with(&format!("{}://", cfg.protocol)) {
                fail(EX_USAGE, format!("expected a {}:// URI", cfg.protocol));
            }
            if dry_run {
                println!("client_exe={}", config::resolve_client(&cfg, &config_path).display());
                println!("uri={}", launcher::redact_uri(&uri));
                return;
            }
            logger.info(&format!("launch requested: {}", launcher::redact_uri(&uri)));
            if let Err(e) = patcher::apply(&cfg, &config_path, &logger) {
                logger.error(&format!("patch step failed: {e}"));
                fail(EX_SOFTWARE, e);
            }
            if let Err(e) = launcher::launch(&cfg, &config_path, &uri, &logger) {
                logger.error(&format!("launch failed: {e}"));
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
        Action::Help | Action::Version => unreachable!(),
    }
}

fn fail(code: i32, message: impl std::fmt::Display) -> ! {
    eprintln!("bloxxia-strap: {message}");
    process::exit(code)
}

fn print_help() {
    println!("bloxxia-strap — lightweight Bloxxia protocol wrapper\n\nUSAGE:\n  bloxxia-strap.exe [OPTIONS] <URI>\n  bloxxia-strap.exe [OPTIONS] --register | --unregister\n\nOPTIONS:\n  --config <PATH>  Use an alternate config.json\n  --dry-run        Resolve and print launch target without changing files or launching\n  -h, --help       Show help\n  -V, --version    Show version\n\nThe default config.json and log are beside the executable.");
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
