//! Archive volume structure: header chunks, entry descriptors, and format constants.

mod archive_constants;
mod archive_descriptor;
mod archive_file_descriptor;
mod archive_header;
mod archive_precedence;
mod archive_reader;
mod archive_volume_contents;
mod metadata;
mod name_table;

pub use archive_constants::{
  CHUNK_ID_DATA, CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE,
  DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
pub use archive_descriptor::ArchiveDescriptor;
pub use archive_file_descriptor::ArchiveFileDescriptor;
pub use archive_precedence::ArchivePrecedence;
pub(crate) use archive_reader::ArchiveReader;
pub(crate) use archive_volume_contents::ArchiveVolumeContents;
pub(crate) use metadata::ArchiveEntryNaming;
pub use metadata::{ArchiveDataRoot, ArchiveHeaderItem, ArchiveMetadata};
