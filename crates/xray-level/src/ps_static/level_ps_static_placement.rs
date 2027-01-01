use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::{Matrix4x4, Vector3d};

/// Game type word that admits every mode, as single-player placements hold.
pub(crate) const PS_STATIC_ALL_GAME_TYPES: u16 = u16::MAX;

/// One particle effect placed in a level, read by `CLevel::Load`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelPsStaticPlacement {
  /// Game modes the effect plays in. Absent in version 0, where it plays in all of them.
  pub game_types: Option<u16>,
  /// Effect to play, a definition inside `particles.xr` rather than a file.
  pub effect: String,
  /// Transform of the effect; the engine raises it by a centimetre on load.
  pub transform: Matrix4x4,
}

impl LevelPsStaticPlacement {
  /// Game type bit of single player, `eGameIDSingle`.
  const SINGLE_PLAYER: u16 = 1;

  /// Returns the placement's position, the transform's translation row.
  pub const fn get_position(&self) -> Vector3d<f32> {
    self.transform.get_translation()
  }

  /// Returns whether the effect plays in every mode.
  pub fn is_every_game_type(&self) -> bool {
    self.game_types.is_none_or(|types| types == PS_STATIC_ALL_GAME_TYPES)
  }

  /// Returns whether the effect plays in single player, as `CLevel::Load_GameSpecific_After` decides.
  pub fn is_single_player(&self) -> bool {
    self.game_types.is_none_or(|types| types & Self::SINGLE_PLAYER != 0)
  }

  /// Reads one placement, whose game type word is present from `version` 1 on.
  ///
  /// # Errors
  ///
  /// Returns an error when the payload ends inside the record.
  pub fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>, version: u32) -> XrfResult<Self> {
    let game_types: Option<u16> = if version > 0 { Some(reader.read_u16()?) } else { None };

    Ok(Self {
      game_types,
      effect: reader.read_w1251_string()?,
      transform: reader.read_xr()?,
    })
  }

  /// Writes one placement.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    if let Some(game_types) = self.game_types {
      writer.write_u16(game_types)?;
    }

    writer.write_w1251_string(&self.effect)?;
    writer.write_xr(&self.transform)?;

    Ok(())
  }
}
