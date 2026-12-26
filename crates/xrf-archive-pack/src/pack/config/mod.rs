//! Configuration of a packing run and the files it is read from. Run options are in
//! [`crate::pack::ArchivePackOptions`].
//!
//! - [`codec`] reads and writes the LTX and JSON files.
//! - [`header`] holds the `[header]` of every volume.
//! - [`volume`] holds the volume settings, shared with patches.

mod archive_pack_config;
mod archive_pack_config_rules;
mod archive_pack_directory;
mod codec;
mod header;
mod volume;

#[cfg(test)]
mod tests;

pub use archive_pack_config::ArchivePackConfig;
pub use archive_pack_directory::ArchivePackDirectory;
pub use codec::ArchivePackConfigJson;
pub use header::{ArchivePackHeader, ArchivePackHeaderEntry};
pub use volume::{ArchivePackMode, ArchiveVolumeExtension, ArchiveVolumeSettings};
