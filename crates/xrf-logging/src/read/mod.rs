//! A log file read back as its records, for a reader apart from the process that wrote it, as the game's bridge.

pub(crate) mod log_line_read;
pub(crate) mod log_record;
pub(crate) mod log_record_head;
pub(crate) mod log_records;
