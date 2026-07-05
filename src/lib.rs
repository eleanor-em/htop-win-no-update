pub mod app;
pub mod config;
pub mod data;
pub mod input;
pub mod json;
pub mod system;
pub mod terminal;
pub mod ui;

// Auto-update / network installer removed in this fork — the binary has no
// network capability. (Was src/installer.rs, WinHTTP-based self-updater.)
