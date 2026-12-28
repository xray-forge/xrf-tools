use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader};
use xrf_error::XrfResult;

use crate::level::sectors::level_sector::LevelSector;

/// Sectors of a compiled level, the `fsL_SECTORS` chunk.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSectorsChunk {
  pub sectors: Vec<LevelSector>,
}

impl LevelSectorsChunk {
  /// `fsL_SECTORS` (`Common/LevelStructure.hpp`).
  pub const CHUNK_ID: u32 = 8;

  /// Reads every sector from a reader positioned at the sectors chunk.
  ///
  /// # Errors
  ///
  /// Returns an error when any sector cannot be read, since skipping one would renumber the sectors portals name.
  pub fn read_from_chunk<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let chunks: Vec<ChunkReader<D>> = reader.read_children()?;
    let mut sectors: Vec<LevelSector> = Vec::with_capacity(chunks.len());

    for mut chunk in chunks {
      sectors.push(LevelSector::read_from_chunk::<D>(&mut chunk)?);
    }

    Ok(Self { sectors })
  }
}
