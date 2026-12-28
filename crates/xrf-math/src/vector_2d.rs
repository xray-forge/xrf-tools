use std::fmt::{self, Display, Formatter};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::XrfError;

use crate::real::Real;

/// Two-component vector, the engine's `Fvector2`, in `f32` (the default) or `f64`; only `f32` is stored.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Vector2d<T = f32> {
  pub x: T,
  pub y: T,
}

/// Formats as `x,y`, as LTX writes a vector.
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
  /// Size of two `f32`s.
  pub const SERIALIZED_SIZE: u64 = 8;
}

impl<T: Real> From<[T; 2]> for Vector2d<T> {
  fn from([x, y]: [T; 2]) -> Self {
    Self::new(x, y)
  }
}

impl<T: Real> FromStr for Vector2d<T> {
  type Err = XrfError;

  /// Parses `x,y` as [`Display`] writes it, allowing whitespace around each number.
  fn from_str(string: &str) -> Result<Self, Self::Err> {
    let parse = |part: &str, axis: &str| {
      part
        .trim()
        .parse::<T>()
        .map_err(|_| XrfError::invalid(format!("Failed to parse vector {axis} value '{}'", part.trim())))
    };
    let mut parts = string.split(',');

    match (parts.next(), parts.next(), parts.next()) {
      (Some(x), Some(y), None) => Ok(Self::new(parse(x, "X")?, parse(y, "Y")?)),
      _ => Err(XrfError::invalid(
        "Failed to parse 2d vector from string, expected 2 numbers",
      )),
    }
  }
}

#[cfg(test)]
mod tests {
  use std::str::FromStr;

  use xrf_error::XrfResult;

  use crate::vector_2d::Vector2d;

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
