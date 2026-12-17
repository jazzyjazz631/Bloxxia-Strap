# bloxxia-strap

Small Rust protocol-handler wrapper for Windows. It has no GUI, telemetry, updater, or bundled runtime. Part 1 keeps the launcher, configuration, registry, patching, logging, and process launch code in separate modules for Part 2 extension.

## Build

On Windows with Rust installed:

```powershell
cargo build --release
New-Item -ItemType Directory -Force .\outputs | Out-Null
Copy-Item target/release/bloxxia-strap.exe .\outputs\bloxxia-strap.exe
```

Or run `./build.ps1` in PowerShell to build and copy the executable to `outputs/`.

The release profile enables LTO, size optimization, one codegen unit, and symbol stripping. Per-Monitor V2 DPI awareness is declared at process start; Part 1 intentionally renders no native UI.

## Setup and use

On first run, `config.json` is created next to `bloxxia-strap.exe`, independent of the current working directory. Edit `client_exe` to the installed Bloxxia player executable. Relative executable paths are resolved relative to `config.json`; the default remains the requested placeholder path. Place optional overlay files under `mods/` next to the config.

```text
bloxxia-strap.exe --register
bloxxia-strap.exe "bloxxia-player://..."
bloxxia-strap.exe --unregister
```

`--config PATH` selects another config file. `--dry-run URI` prints the resolved target and redacted URI without patching or launching. `extra_args` are passed as separate process arguments before the original URI. The wrapper uses direct process spawning, never a shell.

`previous_registry_command` records the prior HKCU URL command on registration. Unregister restores it; if no prior command existed, only the registered command key is deleted. If another program changed the handler after registration, unregister refuses to overwrite that change.

## Extension points

- `config.rs`: versioned settings, validation, defaults, and atomic persistence.
- `registry.rs`: per-user protocol registration and restoration.
- `patcher.rs`: FastFlags JSON merge and recursive mod overlay with first-write backups.
- `launcher.rs`: argument quoting, URI redaction, working directory, and process spawn.
- `logger.rs`: timestamped append-only log beside the executable.
- `main.rs`: CLI parsing, orchestration, and exit codes.

Exit codes: `0` success, `64` usage, `70` runtime/OS operation failure, `78` configuration failure.
