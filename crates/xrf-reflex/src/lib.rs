#![doc = include_str!("../README.md")]

#[cfg(any(windows, test))]
pub(crate) mod nvapi;
pub(crate) mod reflex;
pub(crate) mod reflex_device;
pub(crate) mod reflex_latency_report;
pub(crate) mod reflex_marker;
pub(crate) mod reflex_sleep_mode;
#[cfg(not(target_vendor = "apple"))]
pub(crate) mod vulkan;

#[cfg(test)]
mod tests;

pub use crate::reflex::Reflex;
pub use crate::reflex_latency_report::ReflexLatencyReport;
pub use crate::reflex_marker::ReflexMarker;
pub use crate::reflex_sleep_mode::ReflexSleepMode;
