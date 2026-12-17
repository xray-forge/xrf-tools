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
  ArchiveMetadata, ArchivePrecedence, ArchiveVolumeContents, ArchiveVolumeFormat, CHUNK_ID_FILE_DESCRIPTORS, DbPayload,
  DbPayloadLocation, DbVolumeWriter,
};
pub use xrf_chunk::CHUNK_ID_COMPRESSED_MASK;
pub use xrfdb::{XrfdbEncoder, XrfdbPayload, XrfdbPayloadLocation, XrfdbVolumeWriter};
