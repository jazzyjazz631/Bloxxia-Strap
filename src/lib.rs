//! Reusable core modules for the `bloxxia-strap` binary.
//! Part 2 extends these public modules without coupling the UI to the entrypoint.
pub mod config;
pub mod launcher;
pub mod logger;
pub mod patcher;
pub mod registry;
pub mod settings;
#[cfg(windows)]
pub mod ui;
