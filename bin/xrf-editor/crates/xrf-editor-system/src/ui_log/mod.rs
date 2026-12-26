//! Webview log: the level the page filters at, and the batches it sends to this run's UI log file.

mod batch;
pub(crate) mod commands;
mod request;
#[cfg(test)]
mod tests;

pub(crate) use batch::UiLogBatch;
pub(crate) use request::{UiLogLevel, UiLogRecord};
