use std::time::Duration;

use xrf_error::XrfResult;

use crate::encoding::state_reader::StateReader;
use crate::serialize::state_serialize::StateSerialize;
use crate::serialize::state_writer::StateWriter;

/// Implements [`StateSerialize`] for numbers and flags with the writer's and reader's methods for each type.
macro_rules! serialize_scalars {
  ($($scalar:ty => $write:ident, $read:ident;)*) => {
    $(
      impl StateSerialize for $scalar {
        fn write<W: StateWriter>(&self, writer: &mut W) {
          writer.$write(*self);
        }

        fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
          reader.$read()
        }
      }
    )*
  };
}

serialize_scalars! {
  u8 => write_u8, read_u8;
  u16 => write_u16, read_u16;
  u32 => write_u32, read_u32;
  u64 => write_u64, read_u64;
  i8 => write_i8, read_i8;
  i16 => write_i16, read_i16;
  i32 => write_i32, read_i32;
  i64 => write_i64, read_i64;
  usize => write_length, read_length;
  bool => write_bool, read_bool;
  f32 => write_f32, read_f32;
  f64 => write_f64, read_f64;
}

impl StateSerialize for String {
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.write_str(self);
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.read_str()
  }
}

impl StateSerialize for () {
  /// Writes an empty struct, so a field with nothing in it still exists in a save.
  ///
  /// A tolerant read skips any field that a later build added to it.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_struct();
    writer.end_struct();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    reader.begin_struct()?;

    while let Some(field) = reader.read_field()? {
      reader.skip_field("()", field)?;
    }

    reader.end_struct()
  }
}

impl StateSerialize for Duration {
  /// Writes whole seconds, then nanoseconds.
  fn write<W: StateWriter>(&self, writer: &mut W) {
    writer.begin_struct();
    writer.write_field("seconds");
    writer.write_u64(self.as_secs());
    writer.write_field("nanoseconds");
    writer.write_u32(self.subsec_nanos());
    writer.end_struct();
  }

  fn read(reader: &mut StateReader<'_>) -> XrfResult<Self> {
    const OWNER: &str = "Duration";

    let mut seconds: Option<u64> = None;
    let mut nanoseconds: Option<u32> = None;

    reader.begin_struct()?;

    while let Some(field) = reader.read_field()? {
      match field {
        "seconds" => seconds = Some(reader.read_u64()?),
        "nanoseconds" => nanoseconds = Some(reader.read_u32()?),
        other => reader.skip_field(OWNER, other)?,
      }
    }

    reader.end_struct()?;

    let seconds: u64 = reader.take_field(OWNER, "seconds", seconds)?;
    let nanoseconds: u32 = reader.take_field(OWNER, "nanoseconds", nanoseconds)?;

    Ok(Self::new(seconds, nanoseconds))
  }
}
