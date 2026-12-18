<div align="center">
  <img src="ui/BloxxiaStrap.UI/bloxxia-strap.svg" alt="RigEra logo" width="112" height="112">
  <h1>RigEra</h1>
  <p>A small, local Windows desktop companion for the Bloxxia Revival.</p>
  <p><a href="https://github.com/jazzyjazz631/Bloxxia-Strap/actions/workflows/windows-build.yml"><img src="https://github.com/jazzyjazz631/Bloxxia-Strap/actions/workflows/windows-build.yml/badge.svg" alt="Windows build"></a></p>
</div>

RigEra connects Bloxxia links to the right client, keeps launch settings in one place, and can apply local file overlays. The Rust core handles launches and the `bloxxiaclient:` protocol. A native C# / WPF app manages settings. It has no telemetry or auto-updater.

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
