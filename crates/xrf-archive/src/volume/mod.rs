//! Archive volumes: what describes one and its entries in either format, and how a `.db` volume is laid out.

mod archive_block_table;
mod archive_constants;
mod archive_descriptor;
mod archive_entry_coding;
mod archive_file_descriptor;
mod archive_header;
mod archive_listing;
mod archive_precedence;
mod archive_reader;
mod archive_volume_contents;
mod archive_volume_format;
mod metadata;
mod name_table;

pub use archive_block_table::ArchiveBlockTable;
pub use archive_constants::{
  CHUNK_ID_DATA, CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE,
  DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
pub use archive_descriptor::ArchiveDescriptor;
pub use archive_entry_coding::ArchiveEntryCoding;
pub use archive_file_descriptor::ArchiveFileDescriptor;
pub(crate) use archive_listing::ArchiveListing;
pub use archive_precedence::ArchivePrecedence;
pub(crate) use archive_reader::ArchiveReader;
pub use archive_volume_contents::ArchiveVolumeContents;
pub use archive_volume_format::ArchiveVolumeFormat;
pub(crate) use metadata::ArchiveEntryNaming;
pub use metadata::{ArchiveDataRoot, ArchiveHeaderItem, ArchiveMetadata};
