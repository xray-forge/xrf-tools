//! An object's two packets: the spawn packet and its header, the layout their versions select, the fields xrAI fills
//! in and the update fields a spawn packet alone stands for, and the traits a class payload reads and writes them by.

pub(crate) mod alife_built_fields;
pub(crate) mod alife_packets_read_write;
pub(crate) mod alife_state_read_write;
pub(crate) mod spawn_layout;
pub(crate) mod spawn_packet;
pub(crate) mod spawn_packet_header;
pub(crate) mod zeroed_update_fields;
