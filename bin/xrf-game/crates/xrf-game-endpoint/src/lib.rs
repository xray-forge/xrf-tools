#![doc = include_str!("../README.md")]

pub(crate) mod game_endpoint;
pub(crate) mod game_endpoint_inbox;
pub(crate) mod game_endpoint_message;
pub(crate) mod game_endpoint_output;
pub(crate) mod game_endpoint_report;

#[cfg(test)]
mod tests;

pub use crate::game_endpoint::GameEndpoint;
pub use crate::game_endpoint_message::GameEndpointMessage;
