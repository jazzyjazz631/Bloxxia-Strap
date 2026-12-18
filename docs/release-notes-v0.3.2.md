# Bloxxia Strap v0.3.2

## Fixes

- Added explicit .NET imports for filesystem, LINQ, and task APIs so the WPF settings project compiles reliably in Windows CI.
- Fixed launcher detection assigning a path string as though it were a `FileInfo` object.

The attached v0.3.1 build log confirmed the Rust executable compiled before the settings-app errors occurred. Rebuild this revision on Windows before publishing the release.
