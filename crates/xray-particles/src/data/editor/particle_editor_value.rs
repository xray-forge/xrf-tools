use serde::{Deserialize, Serialize};
use xray_chunk::{ChunkDataSource, ChunkReader, ChunkWriter, XrayRead, XrayWrite};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

use crate::data::editor::particle_editor_domain::ParticleEditorDomain;
use crate::data::editor::particle_editor_value_kind::ParticleEditorValueKind;

/// Value of one property, from `EParticleAction`'s `floats`, `vectors`, `domains`, `bools` and `ints` maps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum ParticleEditorValue {
  Float(f32),
  Vector(Vector3d),
  Domain(ParticleEditorDomain),
  Bool(bool),
  Int(i32),
}

impl ParticleEditorValue {
  pub fn get_kind(&self) -> ParticleEditorValueKind {
    match self {
      Self::Float(_) => ParticleEditorValueKind::Float,
      Self::Vector(_) => ParticleEditorValueKind::Vector,
      Self::Domain(_) => ParticleEditorValueKind::Domain,
      Self::Bool(_) => ParticleEditorValueKind::Bool,
      Self::Int(_) => ParticleEditorValueKind::Int,
    }
  }

  /// Reads a value of the same kind as this one; the file does not store the kind.
  ///
  /// # Errors
  ///
  /// Returns an error when the reader ends before the value does.
  pub fn read_same_kind<D: ChunkDataSource>(&self, reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(match self {
      Self::Float(_) => Self::Float(reader.read_f32()?),
      Self::Vector(_) => Self::Vector(reader.read_xr()?),
      Self::Domain(_) => Self::Domain(reader.read_xr()?),
      // `PBool` saves the low byte of a `BOOL`: any non-zero byte is true.
      Self::Bool(_) => Self::Bool(reader.read_u8()? != 0),
      Self::Int(_) => Self::Int(reader.read_i32()?),
    })
  }

  /// Writes the value as `EParticleAction::Save` does.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    match self {
      Self::Float(value) => writer.write_f32(*value)?,
      Self::Vector(value) => writer.write_xr(value)?,
      Self::Domain(value) => writer.write_xr(value)?,
      Self::Bool(value) => writer.write_u8(u8::from(*value))?,
      Self::Int(value) => writer.write_i32(*value)?,
    }

    Ok(())
  }
}
