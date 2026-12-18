<div align="center">
  <img src="ui/BloxxiaStrap.UI/bloxxia-strap.svg" alt="RigEra logo" width="112" height="112">
  <h1>RigEra</h1>
  <p><em>Formerly Bloxxia Strap</em></p>
  <p>A small, local Windows desktop companion for the Bloxxia Revival.</p>
  <p><a href="https://github.com/jazzyjazz631/RigEra/actions/workflows/windows-build.yml"><img src="https://github.com/jazzyjazz631/RigEra/actions/workflows/windows-build.yml/badge.svg" alt="Windows build"></a></p>
</div>

**RigEra** (formerly **Bloxxia Strap**) connects Bloxxia links to the right client, keeps launch settings in one place, and applies local file overlays without getting in the way. The Rust core handles launches and the `bloxxiaclient:` protocol, while a native C# / WPF app manages settings. No telemetry, no auto-updater.

## Features

- **Supported client years:** The settings app and config accept 2022, 2023, and 2024 only. Client detection looks in `%LOCALAPPDATA%\Bloxxia\Versions\version-*\<year>` and keeps the selected player matched to its year. 2022 and 2023 route to the website; 2024 routes to the configured launcher.
- **Automatic client detection:** Finds Bloxxia executables under standard per-user install folders (including `%LOCALAPPDATA%\Bloxxia\Bloxxia.exe`), with manual path selection when needed.
- **Safe protocol registration:** Registers and restores the `bloxxiaclient:` handler strictly for the current Windows user. Never writes to `HKLM` and refuses to overwrite a handler that was modified after registration.
- **Local mod overlays with backups:** Overlays files from `mods/` onto the selected player folder, skipping overlay work when the folder is empty. First-write backups can be restored in one action.
- **Native settings UI:** Desktop app with Light, Dark, Classic monochrome, and System themes.
- **Windows graphics preference:** Opens Windows Graphics settings so users with multiple GPUs can choose High performance for the year-specific player. This may help on hybrid-GPU systems, but does not guarantee higher FPS.
- **Built-in diagnostics:** Check protocol health and mod file count, open the mods folder or local log, and verify launch routing with a dry run.
- **Portable defaults:** Settings and logs stay next to the executable by default, and relative paths resolve from the config file directory.

Use only add-on files allowed by the Bloxxia team. RigEra does not bypass client integrity checks or force renderer APIs. Bloxxia does not support local engine flag overrides, so renderer changes such as OpenGL or Vulkan are not exposed as launch options.

## Download and install

Grab the latest build from the [GitHub Releases](https://github.com/jazzyjazz631/RigEra/releases) page. Version tags publish the core, settings app, and per-user installer together. The installer runs without administrator rights and adds Start Menu and desktop shortcuts.

## Build on Windows

Install the stable Rust toolchain, .NET 8 SDK, Python 3, and NSIS. From PowerShell in the repository root:

```powershell
./build.ps1
