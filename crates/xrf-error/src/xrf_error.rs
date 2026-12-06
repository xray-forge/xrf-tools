use std::error::Error;
use std::io::{Error as IoError, ErrorKind};

use thiserror::Error as ThisError;
use xrf_error_derive::ErrorConstructors;

/// Error produced by XRF tools and libraries.
///
/// Internal to Rust: a boundary carries one as its message. What a surface reports about the data it judged is a
/// finding of that domain's own type, never one of these.
#[derive(ThisError, Clone, Debug, ErrorConstructors)]
pub enum XrfError {
  /// A request this code does not handle: an operation, format version or variant it was not built for.
  #[constructor]
  #[error("Unsupported error: {message}")]
  Unsupported { message: String },
  /// A state the code should never reach, or a failure from a dependency that says nothing about the input.
  #[constructor]
  #[error("Internal error: {message}")]
  Internal { message: String },
  /// What was asked for is not there: a file, an entry, a section or a name.
  #[constructor]
  #[error("Not found error: {message}")]
  NotFound { message: String },
  /// Data or a request that cannot be read or used as given: a malformed file, a value out of its range, an argument
  /// that names nothing usable.
  #[constructor]
  #[error("Invalid error: {message}")]
  Invalid { message: String },
  /// A value that cannot be written to, or read from, its serialized form: a binary format, JSON or another text form.
  #[constructor]
  #[error("Serialization error: {message}")]
  Serialization { message: String },
  #[error("Ltx parse error: {line}:{col} {message}")]
  LtxParse { line: usize, col: usize, message: String },
  /// A scheme declaration that cannot be read as one: a defect in the scheme files, not in the configs they judge.
  #[error("Ltx scheme error [{section}] {field} : {message}")]
  LtxScheme {
    section: String,
    field: String,
    message: String,
  },
  /// An operation stopped at a safe boundary because it was asked to.
  ///
  /// Control flow rather than a failure: it exists so a cancellation check composes with `?` and can break a parallel
  /// iterator, which stops on an error and on nothing else. An operation is expected to catch its own and report what
  /// it completed, so this reaching a caller means one forgot to.
  #[constructor]
  #[error("Cancelled: {message}")]
  Cancelled { message: String },
  #[error("IO error: {message}")]
  Io { message: String, kind: ErrorKind },
}

impl XrfError {
  pub fn new_ltx_parse_error<T>(line: usize, col: usize, message: T) -> Self
  where
    T: Into<String>,
  {
    Self::LtxParse {
      line,
      col,
      message: message.into(),
    }
  }

  pub fn new_ltx_scheme_error<S, F, M>(section: S, field: F, message: M) -> Self
  where
    S: Into<String>,
    F: Into<String>,
    M: Into<String>,
  {
    Self::LtxScheme {
      section: section.into(),
      field: field.into(),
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
  fn formats_ltx_scheme_declaration_errors_by_section_and_field() {
    assert_eq!(
      XrfError::new_ltx_scheme_error("section", "field", "message").to_string(),
      "Ltx scheme error [section] field : message"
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
  fn a_message_boundary_takes_the_display_text() {
    let message: String = XrfError::new_not_found_error("level").into();

    assert_eq!(message, "Not found error: level");
  }
}
