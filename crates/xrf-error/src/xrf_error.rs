use std::error::Error;
use std::fmt::Debug;
use std::io::{Error as IoError, ErrorKind};

use thiserror::Error as ThisError;

/// Error produced by XRF tools and libraries.
///
/// Internal to Rust: a boundary carries one as its message. What a surface reports about the data it judged is a
/// finding of that domain's own type, never one of these.
#[derive(ThisError, Clone, Debug)]
pub enum XrfError {
  /// A request this code does not handle: an operation, format version or variant it was not built for.
  #[error("Unsupported error: {message}")]
  Unsupported { message: String },
  /// A state the code should never reach, or a failure from a dependency that says nothing about the input.
  #[error("Internal error: {message}")]
  Internal { message: String },
  /// What was asked for is not there: a file, an entry, a section or a name.
  #[error("Not found error: {message}")]
  NotFound { message: String },
  /// Data or a request that cannot be read or used as given: a malformed file, a value out of its range, an argument
  /// that names nothing usable.
  #[error("Invalid error: {message}")]
  Invalid { message: String },
  /// A value that cannot be written to, or read from, its serialized form: a binary format, JSON or another text form.
  #[error("Serialization error: {message}")]
  Serialization { message: String },
  /// Text that does not parse, placed at the 1-based `line` and character `col` where its parser stopped, so a report
  /// can point at the spot rather than quote a message.
  #[error("Syntax error: {line}:{col} {message}")]
  Syntax { line: usize, col: usize, message: String },
  /// An operation stopped at a safe boundary because it was asked to.
  #[error("Cancelled: {message}")]
  Cancelled { message: String },
  #[error("IO error: {message}")]
  Io { message: String, kind: ErrorKind },
}

impl XrfError {
  pub fn new_unsupported_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Unsupported {
      message: message.into(),
    }
  }

  pub fn new_internal_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Internal {
      message: message.into(),
    }
  }

  pub fn new_not_found_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::NotFound {
      message: message.into(),
    }
  }

  pub fn new_invalid_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Invalid {
      message: message.into(),
    }
  }

  pub fn new_serialization_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Serialization {
      message: message.into(),
    }
  }

  pub fn new_syntax_error<T>(line: usize, col: usize, message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Syntax {
      line,
      col,
      message: message.into(),
    }
  }

  pub fn new_cancelled_error<T>(message: T) -> Self
  where
    T: Into<String>,
  {
    Self::Cancelled {
      message: message.into(),
    }
  }

  pub fn new_io_error<T>(message: T, kind: ErrorKind) -> Self
  where
    T: Into<String>,
  {
    Self::Io {
      message: message.into(),
      kind,
    }
  }

  /// Refuses a format check that did not hold, with `message` as the invalid error.
  #[inline]
  pub fn ensure(condition: bool, message: &str) -> Result<(), Self> {
    if condition {
      Ok(())
    } else {
      Err(Self::new_invalid_error(message))
    }
  }

  /// Refuses a container whose length is not the one its format declared.
  #[inline]
  pub fn ensure_length<T>(container: &[T], expected_len: usize, message: &str) -> Result<(), Self> {
    if container.len() == expected_len {
      Ok(())
    } else {
      Err(Self::new_invalid_error(format!(
        "Expected container size to match value, actual size - {}, expected - {}. {}",
        container.len(),
        expected_len,
        message
      )))
    }
  }

  /// Refuses two values a format requires to be equal, naming both.
  #[inline]
  pub fn ensure_equal<T: PartialEq + Debug>(first: T, second: T, message: &str) -> Result<(), Self> {
    if first == second {
      Ok(())
    } else {
      Err(Self::new_invalid_error(format!(
        "Expected values to be equal, left - {first:?}, right - {second:?}. {message}"
      )))
    }
  }

  /// Refuses two values a format requires to differ, naming both.
  #[inline]
  pub fn ensure_not_equal<T: PartialEq + Debug>(first: T, second: T, message: &str) -> Result<(), Self> {
    if first != second {
      Ok(())
    } else {
      Err(Self::new_invalid_error(format!(
        "Expected values not to be equal, left - {first:?}, right - {second:?}. {message}"
      )))
    }
  }
}

impl From<IoError> for XrfError {
  fn from(value: IoError) -> Self {
    Self::Io {
      message: value.to_string(),
      kind: value.kind(),
    }
  }
}

impl From<Box<dyn Error + Send + Sync>> for XrfError {
  fn from(value: Box<dyn Error + Send + Sync>) -> Self {
    Self::Internal {
      message: value.to_string(),
    }
  }
}

/// A boundary that carries messages rather than errors, as an editor command does, takes one with `?`.
impl From<XrfError> for String {
  fn from(value: XrfError) -> Self {
    value.to_string()
  }
}

#[cfg(test)]
mod tests {
  use std::io::{Error as IoError, ErrorKind};

  use super::XrfError;

  #[test]
  fn formats_a_syntax_error_by_its_position() {
    assert_eq!(
      XrfError::new_syntax_error(3, 12, "unclosed header").to_string(),
      "Syntax error: 3:12 unclosed header"
    );
  }

  #[test]
  fn io_conversion_preserves_kind_beside_the_message() {
    let error: XrfError = IoError::new(ErrorKind::NotFound, "missing file").into();

    assert!(matches!(
      &error,
      XrfError::Io {
        message,
        kind: ErrorKind::NotFound,
      } if message == "missing file"
    ));
    assert_eq!(error.to_string(), "IO error: missing file");
  }

  #[test]
  fn converts_boxed_errors_to_internal() {
    let boxed: XrfError = Box::<dyn std::error::Error + Send + Sync>::from("boxed").into();

    assert!(matches!(&boxed, XrfError::Internal { message } if message == "boxed"));
  }

  #[test]
  fn ensure_passes_a_check_that_holds_and_refuses_one_that_does_not() {
    assert!(XrfError::ensure(true, "unused").is_ok());
    assert_eq!(
      XrfError::ensure(false, "Bad header").unwrap_err().to_string(),
      "Invalid error: Bad header"
    );
  }

  #[test]
  fn ensure_length_names_both_lengths() {
    assert!(XrfError::ensure_length(&[1, 2, 3], 3, "unused").is_ok());
    assert_eq!(
      XrfError::ensure_length(&[1, 2], 3, "Vertices").unwrap_err().to_string(),
      "Invalid error: Expected container size to match value, actual size - 2, expected - 3. Vertices"
    );
  }

  #[test]
  fn ensure_equal_and_not_equal_name_both_values() {
    assert!(XrfError::ensure_equal(4, 4, "unused").is_ok());
    assert_eq!(
      XrfError::ensure_equal(4, 5, "Version").unwrap_err().to_string(),
      "Invalid error: Expected values to be equal, left - 4, right - 5. Version"
    );
    assert!(XrfError::ensure_not_equal("a", "b", "unused").is_ok());
    assert_eq!(
      XrfError::ensure_not_equal("a", "a", "Name").unwrap_err().to_string(),
      "Invalid error: Expected values not to be equal, left - \"a\", right - \"a\". Name"
    );
  }

  #[test]
  fn a_message_boundary_takes_the_display_text() {
    let message: String = XrfError::new_not_found_error("level").into();

    assert_eq!(message, "Not found error: level");
  }
}
