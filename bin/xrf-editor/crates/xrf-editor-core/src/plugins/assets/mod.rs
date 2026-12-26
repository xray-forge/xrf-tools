//! Mounted asset roots over IPC: listing, probing, reading and change events.

pub(crate) mod commands;
mod plugin;
pub(crate) mod routes;

pub use plugin::AssetsPlugin;
