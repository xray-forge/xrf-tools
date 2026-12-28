use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkLine, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_bytes::FormatWidth;
use xrf_error::XrfResult;
use xrf_math::Matrix4x4;

/// One volumetric fog body of a level, `dx113DFluidData::Load`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelFogVolume {
  /// LTX config with the simulation settings of the body, under `$game_config$`.
  pub profile: String,
  /// Bytes that end the profile line, kept for a byte-for-byte rewrite; `\r\n` in every shipped file.
  pub terminator: String,
  /// Transform of the unit cube the body fills.
  pub transform: Matrix4x4,
  /// Transforms of the bodies the simulation flows around, each a unit cube.
  pub obstacles: Vec<Matrix4x4>,
}

impl LevelFogVolume {
  /// Bytes a body occupies before its profile line and its obstacles.
  pub const FIXED_SIZE: u64 = Matrix4x4::SERIALIZED_SIZE + 4;
}

impl ChunkReadWrite for LevelFogVolume {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let profile: ChunkLine = reader.read_w1251_line()?;
    let transform: Matrix4x4 = reader.read_xr()?;
    let count: u32 = reader.read_u32()?;
    let mut obstacles: Vec<Matrix4x4> =
      reader.reserve_declared(count.into(), Matrix4x4::SERIALIZED_SIZE, "fog volume obstacles")?;

    for _ in 0..count {
      obstacles.push(reader.read_xr()?);
    }

    Ok(Self {
      profile: profile.value,
      terminator: profile.terminator,
      transform,
      obstacles,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_w1251_line(&self.profile, &self.terminator)?;
    writer.write_xr(&self.transform)?;
    writer.write_u32(u32::narrow(self.obstacles.len(), "fog volume obstacles")?)?;

    for obstacle in &self.obstacles {
      writer.write_xr(obstacle)?;
    }

    Ok(())
  }
}
