use std::any::type_name;
use std::str::FromStr;

use xrf_error::{XrfError, XrfResult};

use crate::syntax::read_engine_bool;

/// Field reader of the section an [`crate::LtxRead`] found; a key written twice reads as its last value.
pub trait LtxSectionRead {
  fn get(&self, key: &str) -> Option<&str>;

  /// Returns the value as `CInifile::r_bool` reads it, or `None` when the section lacks the key.
  fn get_bool(&self, key: &str) -> Option<bool> {
    self.get(key).map(read_engine_bool)
  }

  /// Returns a required field parsed strictly as `T`.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the section lacks the field, or its value is not a valid `T`.
  fn read_field<T: FromStr>(&self, key: &str) -> XrfResult<T> {
    let value: &str = self
      .get(key)
      .ok_or_else(|| XrfError::invalid(format!("Field '{key}' was not found in ltx file")))?;

    value.parse::<T>().map_err(|_| {
      XrfError::invalid(format!(
        "Failed to parse ltx field '{key}' value '{value}', valid {} is expected",
        type_name::<T>(),
      ))
    })
  }

  /// Returns an optional field parsed strictly as `T`, or `None` when the section lacks the key.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the value is not a valid `T`.
  fn read_optional_field<T: FromStr>(&self, key: &str) -> XrfResult<Option<T>> {
    self
      .get(key)
      .map(|value| {
        value.parse::<T>().map_err(|_| {
          XrfError::invalid(format!(
            "Failed to parse optional ltx field '{key}' value '{value}', valid {} is expected",
            type_name::<T>()
          ))
        })
      })
      .transpose()
  }
}

impl<S: LtxSectionRead + ?Sized> LtxSectionRead for &S {
  fn get(&self, key: &str) -> Option<&str> {
    (**self).get(key)
  }
}
