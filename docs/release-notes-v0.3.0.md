# Bloxxia Strap v0.3.0

This update prepares Bloxxia Strap for Bloxxia Revival releases from 2018 through 2024.

## What's new

- Added a separate C# WPF settings app with release-year selection, install path detection, protocol controls, overlay folder settings, and a hand cursor option.
- Added routing for 2018 to 2023 web releases and the 2024 Bloxxia Launcher.
- Added protocol register and restore commands, plus a command to restore backed-up overlay files.
- Added a Windows release workflow. Pushing a version tag builds the Rust core, settings app, and per-user installer, then attaches them to a GitHub Release.
- Added a per-user NSIS installer and a Python release artifact checker.
- Refreshed the settings UI with a light, neutral layout, restrained blue actions, and Per-Monitor V2 DPI awareness.

## Notes

- FastFlags are not included.
- Windows builds require Rust, the .NET 8 SDK, Python 3, and NSIS.
- The settings UI is self-contained for Windows x64.
- Use only add-on files allowed by the Bloxxia team. This project does not bypass Bloxxia client integrity checks.
