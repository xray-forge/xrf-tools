//! Exclusion of concurrent encode runs.

/// Job exclusion group of builds, bump generation and comparisons, which each saturate the shared pool.
pub(crate) const TEXTURE_ENCODE_GROUP: &str = "textures.encode";
