//! Jobs of every domain over IPC: listing, watching and cancelling them.

pub(crate) mod commands;
mod plugin;

pub use plugin::JobsPlugin;
