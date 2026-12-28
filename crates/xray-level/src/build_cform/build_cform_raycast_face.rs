use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector2d;

/// Surface of one collision triangle for the light and AI compilers, `b_rc_face` (`communicate.h`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildCformRaycastFace {
  /// Material, by index into `build.prj`'s material table.
  pub material: u16,
  /// Two bytes `#pragma pack(4)` puts before the game material, kept for a byte-for-byte rewrite.
  pub material_padding: u16,
  /// Game material, by its id in `gamemtl.xr`.
  pub game_material: u32,
  /// Texture coordinates of the three corners.
  pub texture_coordinates: [Vector2d; 3],
  pub reserved: u16,
  /// Padding that ends the record, after `reserved`.
  pub trailing_padding: u16,
}

impl BuildCformRaycastFace {
  /// Bytes one record occupies, padding included.
  pub const SERIALIZED_SIZE: u64 = 36;
}

impl ChunkReadWrite for BuildCformRaycastFace {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let material: u16 = reader.read_u16()?;
    let material_padding: u16 = reader.read_u16()?;
    let game_material: u32 = reader.read_u32()?;
    let mut texture_coordinates: [Vector2d; 3] = [Vector2d::ZERO; 3];

    for coordinate in &mut texture_coordinates {
      *coordinate = reader.read_xr()?;
    }

    Ok(Self {
      material,
      material_padding,
      game_material,
      texture_coordinates,
      reserved: reader.read_u16()?,
      trailing_padding: reader.read_u16()?,
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u16(self.material)?;
    writer.write_u16(self.material_padding)?;
    writer.write_u32(self.game_material)?;

    for coordinate in &self.texture_coordinates {
      writer.write_xr(coordinate)?;
    }

    writer.write_u16(self.reserved)?;
    writer.write_u16(self.trailing_padding)?;

    Ok(())
  }
}
