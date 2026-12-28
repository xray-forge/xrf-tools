//! Writes `.db` volumes: chunk 666 with the header text, chunk 0 with the payloads and chunk 1 with the descriptor
//! rows, all sizes and offsets in 32 bits.

mod archive_compressor;
mod archive_descriptor_table;
mod db_payload;
mod db_payload_location;
mod db_volume_writer;
mod descriptor_name;
#[cfg(test)]
mod tests;

pub use archive_compressor::ArchiveCompressor;
use archive_descriptor_table::ArchiveDescriptorTable;
pub use db_payload::DbPayload;
pub use db_payload_location::DbPayloadLocation;
pub use db_volume_writer::DbVolumeWriter;
use descriptor_name::DescriptorName;
