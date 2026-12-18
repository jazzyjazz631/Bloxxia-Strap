# Bloxxia Strap v0.3.1

## Fixes

- Fixed Windows Rust compilation errors that stopped the release workflow.
- Enabled the `Win32_Security` windows-sys feature required to expose `CreateFileW` on Windows.
- Removed the unused legacy Rust settings UI. The maintained settings app is the C# WPF project in `ui/BloxxiaStrap.UI`.
- Fixed install detection ownership so the launcher and player paths can be collected safely.
- Reduced launch overhead by walking the add-on folder once per launch instead of scanning it twice.
- Skipped overlay work immediately when the add-on folder is absent or empty.
- Avoided cloning every detected path while choosing the newest launcher install.

## Build

The release workflow builds Windows x64 binaries and the installer. A successful build has not yet been confirmed for this revision. Push these changes to `main`, confirm its Actions run succeeds, then tag that commit to publish a release.
