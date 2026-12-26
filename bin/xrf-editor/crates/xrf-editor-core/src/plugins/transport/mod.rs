//! Endpoint of the loopback transport, from which the frontend fetches bulk bytes.

pub(crate) mod commands;
mod plugin;

pub use plugin::TransportPlugin;
