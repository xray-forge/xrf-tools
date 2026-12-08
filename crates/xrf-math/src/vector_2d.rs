use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_chunk::{ChunkFieldReadWrite, ChunkFieldReader, ChunkFieldWriter};
use xrf_error::{XrfError, XrfResult};

use crate::real::Real;

/// Two named components, the engine's `Fvector2`: a texture coordinate, a sprite's size on its sheet. In `f32` (the
/// default) or `f64`; the stored form is `f32`'s alone.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vector2d<T = f32> {
  pub x: T,
  pub y: T,
}

/// `x,y`, as LTX writes a vector.
impl<T: Display> Display for Vector2d<T> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    write!(formatter, "{},{}", self.x, self.y)
  }
}

impl<T: Real> Vector2d<T> {
  pub const ZERO: Self = Self::new(T::ZERO, T::ZERO);

  pub const fn new(x: T, y: T) -> Self {
    Self { x, y }
  }

  pub const fn to_array(self) -> [T; 2] {
    [self.x, self.y]
  }
}

impl Vector2d<f32> {
  /// Two `f32`s.
  pub const SERIALIZED_SIZE: u64 = 8;
}

impl<T: Real> From<[T; 2]> for Vector2d<T> {
  fn from([x, y]: [T; 2]) -> Self {
    Self::new(x, y)
  }
}

/// An `Fvector2`: two floats, as the engine writes one with two `w_float`.
impl ChunkFieldReadWrite for Vector2d<f32> {
  #[inline]
  fn read_fields<R: ChunkFieldReader>(reader: &mut R) -> XrfResult<Self> {
    Ok(Self {
      x: reader.read_f32()?,
      y: reader.read_f32()?,
    })
  }

  #[inline]
  fn write_fields<W: ChunkFieldWriter>(&self, writer: &mut W) -> XrfResult {
    writer.write_f32(self.x)?;
    writer.write_f32(self.y)
  }
}

impl<T: Real> FromStr for Vector2d<T> {
  type Err = XrfError;

  /// Reads `x,y`, whitespace around each number allowed, as [`Display`] writes it.
  fn from_str(string: &str) -> Result<Self, Self::Err> {
    let parse = |part: &str, axis: &str| {
      part
        .trim()
        .parse::<T>()
        .map_err(|_| XrfError::new_invalid_error(format!("Failed to parse vector {axis} value '{}'", part.trim())))
    };
    let mut parts = string.split(',');

    match (parts.next(), parts.next(), parts.next()) {
      (Some(x), Some(y), None) => Ok(Self::new(parse(x, "X")?, parse(y, "Y")?)),
      _ => Err(XrfError::new_invalid_error(
        "Failed to parse 2d vector from string, expected 2 numbers",
      )),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::str::FromStr;

  use xrf_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::XrfResult;

  use crate::vector_2d::Vector2d;

  #[test]
  fn reads_back_what_it_writes() -> XrfResult {
    let original: Vector2d = Vector2d::new(0.25, -1.5);
    let mut writer: ChunkWriter = ChunkWriter::new();

    original.write(&mut writer)?;

    assert_eq!(writer.bytes_written() as u64, Vector2d::SERIALIZED_SIZE);
    assert_eq!(Vector2d::read(&mut ChunkReader::from_bytes(&writer.buffer)?)?, original);

    Ok(())
  }

  #[test]
  fn parses_what_it_displays_and_refuses_another_count() -> XrfResult {
    let original: Vector2d = Vector2d::new(10.5, 20.75);

    assert_eq!(original.to_string(), "10.5,20.75");
    assert_eq!(Vector2d::from_str(" 10.5 , 20.75 ")?, original);
    assert!(Vector2d::<f32>::from_str("1,2,3").is_err());
    assert!(Vector2d::<f32>::from_str("1,y").is_err());

    Ok(())
  }
}
