//! Naming of a volume's entries by its mount prefix, and the data root they are looked up in.

mod archive_data_root;
mod archive_entry_naming;

pub use archive_data_root::ArchiveDataRoot;
pub(crate) use archive_entry_naming::ArchiveEntryNaming;
