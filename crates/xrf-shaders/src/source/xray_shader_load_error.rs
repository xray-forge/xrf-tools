use std::error::Error;
use std::fmt;

use xrf_error::XrfError;

/// Failure of [`XrayShader::load`](crate::XrayShader::load), by kind, so a verifier can report each as its own finding.
///
/// Converts into the [`XrfError`] it holds.
#[derive(Clone, Debug)]
pub enum XrayShaderLoadError {
  /// Source loader's own error, for a file that could not be read.
  Read(XrfError),
  /// Missing shader, or an include found at none of its candidate paths.
  Missing(XrfError),
  /// Malformed `#include` line.
  Syntax(XrfError),
  /// Include of a file that is already being resolved.
  Cycle(XrfError),
}

impl XrayShaderLoadError {
  fn error(&self) -> &XrfError {
    match self {
      Self::Read(error) | Self::Missing(error) | Self::Syntax(error) | Self::Cycle(error) => error,
    }
  }
}

impl fmt::Display for XrayShaderLoadError {
  fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
    self.error().fmt(formatter)
  }
}

impl Error for XrayShaderLoadError {}

impl From<XrayShaderLoadError> for XrfError {
  fn from(value: XrayShaderLoadError) -> Self {
    match value {
      XrayShaderLoadError::Read(error)
      | XrayShaderLoadError::Missing(error)
      | XrayShaderLoadError::Syntax(error)
      | XrayShaderLoadError::Cycle(error) => error,
    }
  }
}
