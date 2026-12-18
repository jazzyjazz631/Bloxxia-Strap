# Bloxxia Strap v0.3.1

## Improvements

- Detect the current `Bloxxia.exe` launcher and remain compatible with `BloxxiaLauncher.exe` installs.
- Add a sidebar-style desktop settings layout, app logo, installer icon, and Start Menu and desktop shortcuts.
- Replace the generic letter badge with a flat strap-buckle mark. Use muted slate and brass accents in light and dark themes.
- Add Light, Dark, Classic monochrome, and System themes.
- Add protocol status, mod file count, backup controls, folder access, launch dry-run, and local log access.
- Keep Rust as the headless launch and protocol core, with C# / WPF for desktop settings.
- Tighten CI permissions and run Rust tests and warning-as-error .NET builds before publishing artifacts.
- Refresh GitHub project documentation and remove client engine override references.

## Compatibility

The config schema remains version 1. Existing config files receive the default Light theme when the `theme` field is absent.
