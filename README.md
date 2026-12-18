# bloxxia-strap

Lightweight Windows launcher and URI helper for Bloxxia Revival, covering 2018 through 2024. Releases 2018 to 2023 open the Bloxxia website. Release 2024 launches the installed Bloxxia Launcher. The app includes a small native settings window and optional file overlays for the 2024 client.

**GitHub repository description:** `A lightweight Windows helper for Bloxxia Revival 2018-2024, with era selection, 2024 launcher support, local install detection, and a native settings app.`

The app is written in Rust and uses Win32 directly. PowerShell builds the installer, NSIS provides the per-user installer script, and Python validates the packaged executable. Those tools add no runtime dependencies.

## Features

- Pick a Bloxxia release from 2018 through 2024.
- Open `bloxxia.de` for 2018 to 2023. Open `BloxxiaLauncher.exe` for 2024.
- Detect player and launcher files under known user profile folders.
- Register and restore the `bloxxiaclient` protocol for the current Windows user.
- Apply optional file overlays to the 2024 player folder, with backups and restore.
- Use a native settings editor with soft hover transitions and an optional hand cursor on controls.
- No FastFlags, .NET runtime, Electron, telemetry, app network requests, or auto-updater.

The optional overlay feature does not bypass Bloxxia integrity checks. Only use files allowed by the Bloxxia team.

## Build and installer

Install Rust, Python 3, and NSIS on Windows. Run in PowerShell:

```powershell
./build.ps1
```

This builds the x64 release binary, checks the PE format and config sample, then compiles `installer/bloxxia-strap.nsi` when `makensis` is installed. Outputs are placed in `outputs/`.

## Use

Run `bloxxia-strap.exe` or `--settings` to open Settings, choose a year, review the detected paths, and press Save. `Open Bloxxia` opens the selected web release or the 2024 launcher.

```text
bloxxia-strap.exe --register
bloxxia-strap.exe "bloxxiaclient://..."
bloxxia-strap.exe --unregister
```

Options include `--config PATH`, `--dry-run URI`, `--help`, and `--version`. The config and log default to the executable's directory, independent of the current working directory. URI contents are redacted in logs. The launcher is started with direct process arguments, without a shell.

## Config

The versioned `config.json` schema is:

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

Existing config files gain defaults for `client_year` and `custom_cursor`. FastFlags fields are ignored when loading older configs and are removed on the next save.

## Project layout

- `src/config.rs`: settings schema, detection defaults, validation, atomic save.
- `src/settings.rs`: install discovery, argument parsing, log formatting.
- `src/registry.rs`: per-user protocol backup, registration, and restore.
- `src/patcher.rs`: recursive overlay, backups, restore, and file count.
- `src/launcher.rs`: web and 2024 launch routing.
- `src/ui/`: Win32 drawing, controls, transitions, and settings pages.
- `build.ps1`: release and installer build.
- `installer/bloxxia-strap.nsi`: per-user setup and uninstall.
- `tools/release_check.py`: executable and config validation.

## Exit codes

- `0`: success
- `64`: command usage error
- `70`: runtime or Windows operation failure
- `78`: configuration or settings window failure
