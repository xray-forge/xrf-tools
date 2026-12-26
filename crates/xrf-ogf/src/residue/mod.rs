//! Departures of a visual from a well-formed chunk tree that the engine's loader does not notice, and the rewrite that
//! removes them.

pub(crate) mod ogf_chunk_access;
pub(crate) mod ogf_normalization;
pub(crate) mod ogf_residue;
pub(crate) mod ogf_residue_cause;
pub(crate) mod ogf_root_chunks;

pub use ogf_chunk_access::OgfChunkAccess;
pub use ogf_normalization::OgfNormalization;
pub use ogf_residue::OgfResidue;
pub use ogf_residue_cause::OgfResidueCause;
