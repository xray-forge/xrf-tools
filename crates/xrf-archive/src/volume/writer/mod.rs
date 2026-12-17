//! The `.db` volume written: chunk 666 with the header text, chunk 0 with the payloads, and chunk 1 with the descriptor
//! rows, every size and offset in 32 bits.

mod archive_descriptor_table;
mod db_payload;
mod db_payload_location;
mod db_volume_writer;
mod descriptor_name;
#[cfg(test)]
mod tests;

use archive_descriptor_table::ArchiveDescriptorTable;
pub use db_payload::DbPayload;
pub use db_payload_location::DbPayloadLocation;
pub use db_volume_writer::DbVolumeWriter;
use descriptor_name::DescriptorName;
