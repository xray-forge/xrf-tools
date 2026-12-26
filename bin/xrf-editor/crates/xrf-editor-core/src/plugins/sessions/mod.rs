//! Session scopes over IPC: sessions are bound to a tool in a window and close with it.

pub(crate) mod commands;
mod plugin;

pub use plugin::SessionsPlugin;
