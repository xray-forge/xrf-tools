#![doc = include_str!("../README.md")]

pub(crate) mod bridge;
pub(crate) mod server;

#[cfg(test)]
mod tests;

pub use crate::bridge::game_bridge::GameBridge;
pub use crate::bridge::game_bridge_build::GameBridgeBuild;
pub use crate::bridge::game_failure::GameFailure;
pub use crate::bridge::log::game_bridge_log_setup::GameBridgeLogSetup;
pub use crate::bridge::log::game_logs::GameLogs;
pub use crate::server::mcp_server::McpServer;
