use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

/// One respawn point of a level, from the `RPOINT_CHUNK` table.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelGameRPoint {
  pub position: Vector3d<f32>,
  pub rotation: Vector3d<f32>,
  pub team: u8,
  pub kind: u8,
  /// Game modes the point is used in; `0xFFFF` for all of them.
  pub game_types: u16,
  /// Spawn preset an item point names, empty on every other kind.
  pub profile: String,
}

impl LevelGameRPoint {
  /// Bytes a point occupies before its profile string.
  pub const FIXED_SIZE: u64 = 12 + 12 + 1 + 1 + 2;

  /// Returns the name of the point's kind, `ERPpointType` (`Common/LevelGameDef.h`), or `None` for a kind the engine
  /// does not name.
  pub const fn get_kind_label(&self) -> Option<&'static str> {
    match self.kind {
      0 => Some("actor spawn"),
      1 => Some("artefact spawn"),
      2 => Some("item spawn"),
      _ => None,
    }
  }
}

impl ChunkReadWrite for LevelGameRPoint {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      position: reader.read_xr()?,
      rotation: reader.read_xr()?,
      team: reader.read_u8()?,
      kind: reader.read_u8()?,
      game_types: reader.read_u16()?,
      profile: reader.read_w1251_string()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_xr(&self.position)?;
    writer.write_xr(&self.rotation)?;
    writer.write_u8(self.team)?;
    writer.write_u8(self.kind)?;
    writer.write_u16(self.game_types)?;
    writer.write_w1251_string(&self.profile)?;

    Ok(())
  }
}
