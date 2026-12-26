use std::fmt::Display;

use crate::xrf_error::XrfError;
use crate::xrf_result::XrfResult;

/// Maps another library's error to an [`XrfError`] variant, keeping its `Display` text.
///
/// Call it only on another library's error: on an [`XrfResult`] it compiles and replaces the variant a caller would
/// match on.
pub trait MapXrfErr<T> {
  /// Converts the error to `Invalid`.
  fn map_invalid_err(self) -> XrfResult<T>;

  /// Converts the error to `Serialization`.
  fn map_serialization_err(self) -> XrfResult<T>;
}

impl<T, E: Display> MapXrfErr<T> for Result<T, E> {
  fn map_invalid_err(self) -> XrfResult<T> {
    self.map_err(|error| XrfError::invalid(error.to_string()))
  }

  fn map_serialization_err(self) -> XrfResult<T> {
    self.map_err(|error| XrfError::serialization(error.to_string()))
  }
}

#[cfg(test)]
mod tests {
  use super::MapXrfErr;
  use crate::xrf_error::XrfError;

  #[test]
  fn maps_a_foreign_error_to_the_named_variant_keeping_its_text() {
    let invalid = Err::<(), _>("bad pixel").map_invalid_err();
    let serde = Err::<(), _>("bad json").map_serialization_err();

    assert!(matches!(&invalid, Err(XrfError::Invalid { message }) if message == "bad pixel"));
    assert!(matches!(&serde, Err(XrfError::Serialization { message }) if message == "bad json"));
    assert_eq!(Ok::<u8, &str>(1).map_serialization_err().ok(), Some(1));
  }
}
