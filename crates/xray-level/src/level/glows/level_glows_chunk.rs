use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;

use crate::level::glows::level_glow::LevelGlow;

/// Glows of a compiled level, the `fsL_GLOWS` chunk, a packed run of records counted by its size.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGlowsChunk {
  pub glows: Vec<LevelGlow>,
}

impl LevelGlowsChunk {
  /// `fsL_GLOWS` (`Common/LevelStructure.hpp`).
  pub const CHUNK_ID: u32 = 7;

  /// Reads every glow from a reader positioned at the glows chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when the chunk does not divide into whole records.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      glows: reader.read_xr_records(LevelGlow::SERIALIZED_SIZE, "level glows chunk")?,
    })
  }
}
