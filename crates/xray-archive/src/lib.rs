#![doc = include_str!("../README.md")]

mod archive_constants;
mod archive_header;
mod db_volume;
mod db_volume_entry;
mod db_volume_reader;
mod metadata;
mod name_table;
mod writer;

pub use archive_constants::CHUNK_ID_FILE_DESCRIPTORS;
pub use db_volume::DbVolume;
pub use db_volume_entry::DbVolumeEntry;
pub use metadata::{ArchiveHeaderItem, ArchiveMetadata};
pub use writer::{ArchiveCompressor, DbPayload, DbPayloadLocation, DbVolumeWriter};
pub use xray_chunk::CHUNK_ID_COMPRESSED_MASK;
