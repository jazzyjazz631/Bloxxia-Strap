# bloxxia-strap

**GitHub description:** A lightweight Windows helper for Bloxxia Revival, with 2018–2023 web routing, 2024 launcher support, protocol links, install detection, and a native settings app.

`bloxxia-strap` is a small, local launcher companion for Bloxxia Revival. Select a release era from 2018 through 2024: years 2018–2023 open [bloxxia.de](https://www.bloxxia.de/), while 2024 starts the installed `BloxxiaLauncher.exe`. It can register the `bloxxiaclient:` protocol for the current Windows user, detect known installation folders, and apply optional local file overlays for the 2024 player.

The core launcher and protocol handling are written in Rust. The settings editor is a separate C# WPF app with no third-party packages. Python is used for a small release artifact checker. PowerShell coordinates builds, and NSIS packages a per-user installer. There is no telemetry, updater, Electron shell, or FastFlags editor.

## Features

- Pick a Bloxxia release from 2018 through 2024.
- Route 2018–2023 to the Bloxxia website and 2024 to its installed launcher.
- Detect known Bloxxia player and launcher files under user profile install roots.
- Register and safely restore the `bloxxiaclient` protocol for the current Windows user.
- Optionally overlay files from `mods_dir` into the 2024 player folder, with first-write backups and restore support in the Rust core.
- Configure the player path, launcher path, release year, protocol, add-on folder, and launch arguments in the C# settings app.
- Store settings and logs next to the executable by default, independent of the current working directory.
- Redact URI contents in logs and launch processes without passing command text through a shell.

Only use add-on files allowed by the Bloxxia team. This tool does not bypass client integrity checks.

## Build on Windows

Install the stable Rust toolchain, .NET 8 SDK, Python 3, and NSIS. From PowerShell in the repository root, run:

```powershell
./build.ps1
```

Build outputs go to `outputs/`:

- `bloxxia-strap.exe`: Rust launcher and protocol handler.
- `BloxxiaStrap.UI.exe`: self-contained x64 C# settings app.
- `bloxxia-strap-setup.exe`: optional per-user installer when NSIS is installed.

The Python checker validates the config sample and Rust executable PE format. It is a packaging sanity check, not a substitute for running the program on Windows.

## GitHub builds and Releases

Pushes to `main` or `master` and pull requests build Windows artifacts in GitHub Actions. To publish a GitHub Release from a terminal, push a version tag after committing the source:

```powershell
git tag v0.3.0
git push origin v0.3.0
```

A pushed `v*` tag builds the executable, settings app, and installer, then attaches all three to a GitHub Release with generated notes. The workflow does not commit binaries back into the source branch.

## Run

Run the settings app directly or start `bloxxia-strap.exe` with no arguments. Save settings, then use **Open Bloxxia**. The Rust executable accepts:

```text
bloxxia-strap.exe [--config PATH] [--dry-run] <bloxxiaclient://...>
bloxxia-strap.exe [--config PATH] --open
bloxxia-strap.exe [--config PATH] --register
bloxxia-strap.exe [--config PATH] --unregister
bloxxia-strap.exe [--config PATH] --restore-mods
bloxxia-strap.exe [--help] [--version]
```

`--dry-run` prints resolved paths and a redacted URI without launching or writing the config. The settings editor accepts `--config PATH`; the Rust app also supports `--settings` as an alias for opening it. Exit codes are `0` success, `64` usage error, `70` runtime error, and `78` configuration or settings error.

## Config schema

The version 1 `config.json` is created beside the executable on first use. Relative paths resolve against the config file directory.

```json
{
  "schema_version": 1,
  "protocol": "bloxxiaclient",
  "client_year": 2024,
  "client_exe": "C:\\Path\\To\\BloxxiaPlayerBeta.exe",
  "launcher_exe": "C:\\Path\\To\\BloxxiaLauncher.exe",
  "custom_cursor": true,
  "previous_registry_command": null,
  "previous_registry_protocol": null,
  "mods_dir": "mods",
  "backup_mods": true,
  "log_enabled": true,
  "extra_args": []
}
```

`previous_registry_command` and `previous_registry_protocol` are managed by protocol registration and allow restoring the previous per-user handler. FastFlags are not part of this schema.

## Source map and extension points

- `src/main.rs`: CLI parsing, exit codes, DPI awareness, command orchestration.
- `src/config.rs`: `Config`, defaults, validation, migration, path resolution, atomic JSON save.
- `src/registry.rs`: `Status`, registration, previous-handler backup and conditional restore.
- `src/patcher.rs`: recursive overlay, first-write backup, restore, and overlay file count.
- `src/launcher.rs`: argument quoting, URI redaction, web/2024 routing, settings process startup.
- `src/settings.rs`: install detection, argument parsing, UTC log formatting.
- `src/logger.rs`: append-only local timestamped log and bounded tail reader.
- `ui/BloxxiaStrap.UI/`: independent .NET 8 WPF settings editor. It edits the version 1 JSON config and invokes the Rust core with explicit arguments.
- `tools/release_check.py`: standard-library-only release validation.
- `build.ps1`, `.github/workflows/windows-build.yml`, `installer/bloxxia-strap.nsi`: local build, CI/release publishing, and per-user setup.

The settings UI follows a restrained system-settings style: light neutral surfaces, blue primary actions, Segoe UI typography, rounded grouped sections, and Per-Monitor V2 DPI awareness. Keep that visual language for future settings pages and dialogs.
