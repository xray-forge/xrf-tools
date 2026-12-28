use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

/// One compiled light source, `R_Light` (`utils/xrLC_Light/R_light.h`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelLight {
  /// Kind of the light: xrLC's `LT_DIRECT` 0, `LT_POINT` 1 or `LT_SECONDARY` 2.
  pub kind: u16,
  /// Global illumination bounce the compiler made this light at.
  pub level: u16,
  pub diffuse: Vector3d<f32>,
  pub position: Vector3d<f32>,
  pub direction: Vector3d<f32>,
  pub range: f32,
  /// Range squared, precomputed by the compiler.
  pub range_squared: f32,
  pub falloff: f32,
  pub attenuation_constant: f32,
  pub attenuation_linear: f32,
  pub attenuation_quadratic: f32,
  /// Radiosity energy, which the runtime never reads.
  pub energy: f32,
  /// Triangle the light was emitted from, used only by the compiler's bounce pass.
  pub triangle: [Vector3d<f32>; 3],
}

impl LevelLight {
  /// `LT_DIRECT`, a light without a position: the sun's or a hemisphere sample's.
  pub const KIND_DIRECTIONAL: u16 = 0;

  /// `LT_POINT`, the only kind `CLight_DB::LoadHemi` turns into a runtime light.
  pub const KIND_POINT: u16 = 1;

  /// Bytes one light occupies.
  pub const SERIALIZED_SIZE: u64 = 2 + 2 + 12 + 12 + 12 + 4 + 4 + 4 + 4 + 4 + 4 + 4 + 36;

  /// Returns whether the runtime would create a light source from this one.
  pub const fn is_point(&self) -> bool {
    self.kind == Self::KIND_POINT
  }

  /// Returns whether the light has a direction rather than a position, `LT_DIRECT`. The light compilers trace every
  /// other kind from its position.
  pub const fn is_directional(&self) -> bool {
    self.kind == Self::KIND_DIRECTIONAL
  }
}

impl ChunkReadWrite for LevelLight {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      kind: reader.read_u16()?,
      level: reader.read_u16()?,
      diffuse: reader.read_xr()?,
      position: reader.read_xr()?,
      direction: reader.read_xr()?,
      range: reader.read_f32()?,
      range_squared: reader.read_f32()?,
      falloff: reader.read_f32()?,
      attenuation_constant: reader.read_f32()?,
      attenuation_linear: reader.read_f32()?,
      attenuation_quadratic: reader.read_f32()?,
      energy: reader.read_f32()?,
      triangle: [reader.read_xr()?, reader.read_xr()?, reader.read_xr()?],
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_u16(self.kind)?;
    writer.write_u16(self.level)?;
    writer.write_xr(&self.diffuse)?;
    writer.write_xr(&self.position)?;
    writer.write_xr(&self.direction)?;
    writer.write_f32(self.range)?;
    writer.write_f32(self.range_squared)?;
    writer.write_f32(self.falloff)?;
    writer.write_f32(self.attenuation_constant)?;
    writer.write_f32(self.attenuation_linear)?;
    writer.write_f32(self.attenuation_quadratic)?;
    writer.write_f32(self.energy)?;

    for vertex in &self.triangle {
      writer.write_xr(vertex)?;
    }

    Ok(())
  }
}
