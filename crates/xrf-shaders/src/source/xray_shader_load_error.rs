use std::error::Error;
use std::fmt;

use xrf_error::XrfError;

/// Why [`XrayShader::load`](crate::XrayShader::load) could not resolve a shader, each kind carrying its message.
///
/// Kept apart from [`XrfError`] because a verifier reports each kind as its own finding.
#[derive(Clone, Debug)]
pub enum XrayShaderLoadError {
  /// The source loader failed to read a file.
  Read(XrfError),
  /// The shader, or a file it includes, is not there.
  Missing(XrfError),
  /// An `#include` line cannot be read as one.
  Syntax(XrfError),
  /// An include reaches a file that is already being resolved.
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
