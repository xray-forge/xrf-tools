use crate::residue::OgfResidue;
use crate::survey::ogf_chunk_entry::OgfChunkEntry;

/// Chunks found in an ogf file, and any bytes the walk could not read as chunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OgfChunkSurvey {
  pub entries: Vec<OgfChunkEntry>,
  pub residue: Option<OgfResidue>,
}
