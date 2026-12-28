//! Walks a visual's chunk tree and records its chunks without interpreting them.

pub(crate) mod ogf_chunk_entry;
pub(crate) mod ogf_chunk_survey;
pub(crate) mod ogf_chunks_processor;

pub use ogf_chunk_entry::OgfChunkEntry;
pub use ogf_chunk_survey::OgfChunkSurvey;
pub use ogf_chunks_processor::OgfChunksProcessor;
