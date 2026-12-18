<div align="center">
  <img src="ui/BloxxiaStrap.UI/bloxxia-strap.svg" alt="Bloxxia Strap logo" width="112" height="112">
  <h1>BloxxSStrap</h1>
  <p>A small, local Windows desktop companion for the Bloxxia Revival.</p>
  <p><a href="https://github.com/jazzyjazz631/Bloxxia-Strap/actions/workflows/windows-build.yml"><img src="https://github.com/jazzyjazz631/Bloxxia-Strap/actions/workflows/windows-build.yml/badge.svg" alt="Windows build"></a></p>
</div>

Bloxxia Strap connects Bloxxia links to the right client, keeps launch settings in one place, and can apply local file overlays. The Rust core handles launches and the `bloxxiaclient:` protocol. A native C# / WPF app manages settings. It has no telemetry or auto-updater.

## Features

- Choose a release era from 2018 through 2024. Years 2018–2023 open the Bloxxia website; 2024 starts the selected launcher executable.
- Detect Bloxxia executables under standard per-user install folders, including `%LOCALAPPDATA%\Bloxxia\Bloxxia.exe`, and choose other paths manually.
- Register and safely restore the `bloxxiaclient:` handler for the current Windows user. It never writes to HKLM and refuses to replace a handler that changed after registration.
- Overlay files from `mods/` onto the selected player folder. Empty folders skip overlay work. First-write backups can be restored with one action.
- Use a desktop settings app with Light, Dark, Classic monochrome, and System themes.
- See protocol health and mod file count, open the mods folder or local log, and check launch routing with a dry run.
- Keep settings and logs next to the executable by default. Relative paths resolve from the config file.

Use only add-on files allowed by the Bloxxia team. This app does not bypass client integrity checks or modify client engine settings.

## Download and install

See the [GitHub Releases](https://github.com/jazzyjazz631/Bloxxia-Strap/releases) page for current downloads. Version tags pushed after this update will publish the core, settings app, and per-user installer together. The installer does not require administrator rights and adds Start Menu and desktop shortcuts.

## Build on Windows

Install the stable Rust toolchain, .NET 8 SDK, Python 3, and NSIS. From PowerShell in the repository root:

```powershell
./build.ps1
```

The script runs the Rust unit tests, builds the Rust launcher, builds and publishes the WPF app, checks the config and executable, and creates the installer when NSIS is installed. Outputs are placed in `outputs/`:

- `bloxxia-strap.exe`: headless Rust protocol handler and launcher core.
- `BloxxiaStrap.UI.exe`: self-contained x64 desktop settings app.
- `bloxxia-strap-setup.exe`: per-user installer.

## Launch and protocol commands

Open the settings app or run `bloxxia-strap.exe` with no arguments. Save settings, then choose **Open Bloxxia**. The Rust executable accepts:

```text
bloxxia-strap.exe [--config PATH] [--dry-run] <bloxxiaclient://...>
bloxxia-strap.exe [--config PATH] --open
bloxxia-strap.exe [--config PATH] --register
bloxxia-strap.exe [--config PATH] --unregister
bloxxia-strap.exe [--config PATH] --restore-mods
bloxxia-strap.exe [--help] [--version]
```

`--dry-run` prints the resolved client and launcher paths, era route, and a redacted URI without launching or writing the config. Exit codes are `0` success, `64` usage error, `70` runtime error, and `78` configuration or settings error.

## Configuration

`config.json` is created next to the executable on first use. Relative paths resolve from the config file directory. `config.example.json` shows the supported fields. The schema version remains `1`; the optional `theme` field defaults to `light` when reading older files.

## Build and release automation

GitHub Actions runs on pushes, pull requests, manual runs, and `v*` tags. It builds and tests Rust, publishes the .NET app, packages the per-user installer, and uploads release artifacts. Pushing a version tag publishes the three Windows files to a GitHub Release.

## Project layout

- `src/`: Rust CLI, launch routing, protocol registration, logging, detection, and overlay/restore logic.
- `ui/BloxxiaStrap.UI/`: native .NET 8 WPF desktop settings app and logo assets.
- `tests/`: Rust integration tests for detection, overlays, restoration, and logging.
- `tools/release_check.py`: config and Windows executable checks.
- `build.ps1`, `.github/workflows/windows-build.yml`, `installer/bloxxia-strap.nsi`: local build, CI, and per-user installer.

## Design and code provenance

The settings layout and release flow borrow general usability ideas from open-source launcher projects. No third-party source code or assets were copied into this repository. See `NOTICE.md` for the projects reviewed and license notes.
