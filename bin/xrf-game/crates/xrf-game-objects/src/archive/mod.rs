//! The state's archive: one writing of each part serving its digest and its save, and the save's reading by name.

pub(crate) mod archived;
pub(crate) mod archived_collections;
pub(crate) mod archived_foreign;
pub(crate) mod archived_numbers;
pub(crate) mod digest_writer;
pub(crate) mod field_digests;
pub(crate) mod state_encoder;
pub(crate) mod state_handle;
pub(crate) mod state_key_space;
pub(crate) mod state_keys;
pub(crate) mod state_read_mode;
pub(crate) mod state_read_note;
pub(crate) mod state_reader;
pub(crate) mod state_resources;
pub(crate) mod state_varint;
pub(crate) mod state_wire;
pub(crate) mod state_writer;
