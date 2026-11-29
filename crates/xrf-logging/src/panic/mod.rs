//! How a panic reads in the log: its thread, place and message, and the backtrace of the code that panicked.

pub(crate) mod log_backtrace;
pub(crate) mod log_backtrace_frame;
pub(crate) mod log_panic;
