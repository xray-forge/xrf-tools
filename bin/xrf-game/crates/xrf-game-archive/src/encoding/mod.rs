//! A save's bytes: the name table and framed fields its encoder writes, and their reading back by name.

pub(crate) mod state_encoder;
pub(crate) mod state_read_mode;
pub(crate) mod state_read_note;
pub(crate) mod state_reader;
pub(crate) mod state_varint;
pub(crate) mod state_wire;
