#![doc = include_str!("../README.md")]
#![cfg(any(windows, target_os = "macos"))]

mod crash_cause;
mod crash_client;
mod crash_connections;
mod crash_message;
mod crash_monitor;
mod crash_monitor_handler;
mod crash_monitor_server;
mod crash_monitor_watchdog;
mod deliberate_crash;
#[cfg(test)]
mod tests;

pub use crate::crash_cause::CrashCause;
pub use crate::crash_client::CrashClient;
pub use crate::crash_monitor::CrashMonitor;
pub use crate::crash_monitor_handler::CrashMonitorHandler;
pub use crate::deliberate_crash::DeliberateCrash;
