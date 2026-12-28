use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;

/// Settings the level editor generated an AI map with, `SAIParams` (`ESceneAIMapTools_Export.h`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildAimapParams {
  /// Side of one node's square cell, in metres; the editor's default is 0.7.
  pub patch_size: f32,
  /// Height of the centre of the tester the editor walks over the scene.
  pub test_height: f32,
  /// Largest height step up to a reachable neighbour.
  pub can_up: f32,
  /// Largest height step down to a reachable neighbour.
  pub can_down: f32,
}

impl BuildAimapParams {
  /// Bytes the settings occupy.
  pub const SERIALIZED_SIZE: u64 = 16;
}

impl ChunkReadWrite for BuildAimapParams {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      patch_size: reader.read_f32()?,
      test_height: reader.read_f32()?,
      can_up: reader.read_f32()?,
      can_down: reader.read_f32()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_f32(self.patch_size)?;
    writer.write_f32(self.test_height)?;
    writer.write_f32(self.can_up)?;
    writer.write_f32(self.can_down)?;

    Ok(())
  }
}
