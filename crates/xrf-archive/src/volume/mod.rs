//! Archive volume structure: header chunks, entry descriptors, and format constants.

mod archive_constants;
mod archive_data_root;
mod archive_descriptor;
mod archive_entry_naming;
mod archive_file_descriptor;
mod archive_header;
mod archive_header_cipher;
mod archive_header_item;
mod archive_metadata;
mod archive_reader;

pub use archive_constants::{
  CHUNK_ID_DATA, CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE,
  DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
pub use archive_data_root::ArchiveDataRoot;
pub use archive_descriptor::ArchiveDescriptor;
pub(crate) use archive_entry_naming::ArchiveEntryNaming;
pub use archive_file_descriptor::ArchiveFileDescriptor;
pub use archive_header_item::ArchiveHeaderItem;
pub use archive_metadata::ArchiveMetadata;
pub(crate) use archive_reader::ArchiveReader;
