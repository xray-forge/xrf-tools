use uuid::Uuid;
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Quat, Vec3};
use xrf_spawn::{ClsId, GameVertexId, SpawnId};

use crate::encoding::state_reader::StateReader;
use crate::serialize::state_serialize::StateSerialize;
use crate::serialize::state_writer::StateWriter;

impl StateSerialize for Vec3 {
  /// Writes `x`, `y`, then `z`.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.to_array().write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    <[f32; 3]>::read(reader).map(Self::from_array)
  }
}

impl StateSerialize for Quat {
  /// Writes `x`, `y`, `z`, then `w`.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.to_array().write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    <[f32; 4]>::read(reader).map(Self::from_array)
  }
}

impl StateSerialize for ClsId {
  /// Writes the class name as configs spell it.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_str(self.get_class_name());
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let name: String = reader.read_str()?;

    Self::from_class_name(&name).ok_or_else(|| XrfError::serialization(format!("A save names class '{name}', unknown")))
  }
}

impl StateSerialize for Uuid {
  /// Writes its text.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_str(&self.to_string());
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    let text: String = reader.read_str()?;

    Self::parse_str(&text).map_err(|error| XrfError::serialization(format!("A save holds the GUID '{text}': {error}")))
  }
}

impl StateSerialize for GameVertexId {
  /// Writes the number alone.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    u32::read(reader).map(Self)
  }
}

impl StateSerialize for SpawnId {
  /// Writes the number alone.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    self.0.write(writer);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    u32::read(reader).map(Self)
  }
}
