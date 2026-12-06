use std::path::Path;

use xrf_error::XrfResult;

/// Loads shader source bytes for `XrayShader` import resolution.
///
/// `Ok(None)` means the path does not exist. Other loading failures are
/// returned as `Err` and preserve the caller's storage-specific context.
pub trait XrayShaderSourceLoader {
  fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>>;
}
