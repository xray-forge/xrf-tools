//! Traits for typed payloads that read themselves from a chunk and write themselves back.

pub(crate) mod chunk_field_read_write;
pub(crate) mod chunk_field_read_write_list;
pub(crate) mod chunk_field_read_write_optional;
pub(crate) mod chunk_read_write;
pub(crate) mod chunk_read_write_list;
pub(crate) mod chunk_read_write_optional;
pub(crate) mod chunk_record;
