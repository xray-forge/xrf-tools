#![doc = include_str!("../README.md")]

mod archive_buffer;
mod archive_project;
mod archive_read_policy;
mod archive_read_result;
mod archive_volume_discovery;
mod payload;
mod volume;
mod xrfdb;

pub use archive_project::ArchiveProject;
pub use archive_read_policy::{ARCHIVE_READ_POLICY, ArchiveReadPolicy};
pub use archive_read_result::ArchiveReadResult;
pub use payload::{ArchiveCompressor, ArchiveOpenVolumes, ArchiveSharedPayload};
pub use volume::{
  ArchiveBlockTable, ArchiveDataRoot, ArchiveDescriptor, ArchiveEntryCoding, ArchiveFileDescriptor, ArchiveHeaderItem,
  ArchiveMetadata, ArchivePrecedence, ArchiveVolumeContents, ArchiveVolumeFormat, CHUNK_ID_DATA,
  CHUNK_ID_FILE_DESCRIPTORS, CHUNK_ID_METADATA, DESCRIPTOR_ROW_FIELDS_SIZE, DESCRIPTOR_ROW_SIZE_FIELD_SIZE,
};
pub use xrf_chunk::{CHUNK_HEADER_SIZE, CHUNK_ID_COMPRESSED_MASK, CHUNK_SIZE_FIELD_SIZE};
pub use xrfdb::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};
