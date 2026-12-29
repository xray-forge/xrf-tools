use uuid::Uuid;
use xrf_error::{XrfError, XrfResult};
use xrf_math::glam::{Quat, Vec3};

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
