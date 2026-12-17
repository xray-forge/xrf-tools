//! The engine's own volume: chunk 666 with the header text, chunk 0 with the payloads, and chunk 1 with the descriptor
//! rows, every size and offset in 32 bits.

mod archive_descriptor_table;
mod archive_volume_layout;
mod db_entry;
mod db_payload_location;
mod db_set_format;
mod db_volume;
mod descriptor_name;

use archive_descriptor_table::ArchiveDescriptorTable;
use archive_volume_layout::ArchiveVolumeLayout;
use db_entry::DbEntry;
use db_payload_location::DbPayloadLocation;
pub(crate) use db_set_format::DbSetFormat;
use db_volume::DbVolume;
use descriptor_name::DescriptorName;
