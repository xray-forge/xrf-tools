//! Packing of a source tree into a volume set, `.db` or `.xrfdb`.
//!
//! - [`config`] holds the packing configuration and its file formats.
//! - [`source`] selects the entries and registers their engine names.
//! - [`volume`] writes the entries into volumes and reads what the destination already holds.
//! - [`events`] reports the decisions of a run.

pub(crate) mod config;
pub(crate) mod events;
pub(crate) mod source;
pub(crate) mod volume;

mod archive_pack_entry_outcome;
mod archive_pack_options;
mod archive_pack_result;
mod archive_packer;

#[cfg(test)]
mod tests;

pub use archive_pack_entry_outcome::ArchivePackEntryOutcome;
pub use archive_pack_options::ArchivePackOptions;
pub use archive_pack_result::ArchivePackResult;
pub use archive_packer::ArchivePacker;
