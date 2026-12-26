use std::path::Path;

use xrf_error::XrfResult;

/// Storage that shader sources are loaded from.
///
/// `Ok(None)` means the path does not exist, so the next include candidate is tried. `Err` means the file exists but
/// cannot be read.
pub trait XrayShaderSourceLoader {
  fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>>;
}
