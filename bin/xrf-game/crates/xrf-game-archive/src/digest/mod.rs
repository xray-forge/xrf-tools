//! The digest's writing: values in order into one hash, or one hash per field path to tell where two states part.

pub(crate) mod digest_writer;
pub(crate) mod field_digests;
pub(crate) mod state_hasher;
