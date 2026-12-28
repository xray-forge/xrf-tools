//! Archive volumes: their descriptors, which both formats share, and the reader that picks the format.

mod archive_block_table;
mod archive_descriptor;
mod archive_entry_coding;
mod archive_file_descriptor;
mod archive_listing;
mod archive_precedence;
mod archive_reader;
mod archive_volume_contents;
mod archive_volume_format;
mod metadata;

pub use archive_block_table::ArchiveBlockTable;
pub use archive_descriptor::ArchiveDescriptor;
pub use archive_entry_coding::ArchiveEntryCoding;
pub use archive_file_descriptor::ArchiveFileDescriptor;
pub(crate) use archive_listing::ArchiveListing;
pub use archive_precedence::ArchivePrecedence;
pub(crate) use archive_reader::ArchiveReader;
pub use archive_volume_contents::ArchiveVolumeContents;
pub use archive_volume_format::ArchiveVolumeFormat;
pub use metadata::ArchiveDataRoot;
pub(crate) use metadata::ArchiveEntryNaming;
