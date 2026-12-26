//! Report shapes several commands share. A shape of one command stays beside it, in `<command>/report.rs`.
//!
//! Paths are portable display strings, because serializing a `PathBuf` fails for a host name that is not valid Unicode.

mod file_conversion_report;
mod skipped_mount_report;

pub use file_conversion_report::FileConversionReport;
pub use skipped_mount_report::SkippedMountReport;
