//! Digests of the state: one hash of all values, or one for each field to find a difference.

pub(crate) mod digest_writer;
pub(crate) mod field_digests;
pub(crate) mod state_hasher;
