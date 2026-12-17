#![doc = include_str!("../README.md")]

mod commands;
pub mod ipc;
pub mod plugin;
mod request;
mod routes;
#[cfg(test)]
mod tests;
