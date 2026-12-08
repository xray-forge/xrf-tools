//! A volume's `[header]` metadata and how its entry point names the volume's entries.

mod archive_data_root;
mod archive_entry_naming;
mod archive_header_item;
mod archive_metadata;

pub use archive_data_root::ArchiveDataRoot;
pub(crate) use archive_entry_naming::ArchiveEntryNaming;
pub use archive_header_item::ArchiveHeaderItem;
pub use archive_metadata::ArchiveMetadata;
