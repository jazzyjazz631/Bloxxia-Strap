# Contributing

Bug reports and focused pull requests are welcome.

## Before opening a pull request

- Check the existing issues for a matching report.
- Keep launch routing, protocol registration, and filesystem changes explicit and testable.
- Do not add telemetry, an updater, client engine override settings, or bundled revival clients.
- Do not include private game links, account tokens, personal paths, or unredacted logs in an issue.
- Include the Windows version, selected release era, and the exact error text when reporting a bug.

## Build and verify

On Windows, install stable Rust, the .NET 8 SDK, Python 3, and NSIS, then run:

```powershell
./build.ps1
```

The build script runs Rust tests, builds the core and WPF app, validates the example config and executable, and packages the per-user installer.

## Pull request checklist

- [ ] Describe the user-visible behavior and affected files.
- [ ] Add or update tests for changes to launch, detection, protocol, or overlay behavior.
- [ ] Run `./build.ps1` on Windows and report the result.
- [ ] Confirm no personal paths, live join links, or generated binaries were added.
