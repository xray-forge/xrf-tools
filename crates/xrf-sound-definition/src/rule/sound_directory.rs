use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

use crate::rule::sound_mask::SoundMask;

/// Path of a directory under `sounds`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundDirectory {
  path: XrayLogicalPath,
}

impl SoundDirectory {
  /// Creates the path, which takes either slash and any case.
  ///
  /// # Errors
  ///
  /// Returns an error when `path` is no path or has a `*`.
  pub fn new(path: &str) -> XrfResult<Self> {
    if path.contains(SoundMask::WILDCARD) {
      return Err(XrfError::invalid(format!(
        "the directory '{path}' has a *, which only a list of files takes"
      )));
    }

    Ok(Self {
      path: XrayLogicalPath::new(path)?,
    })
  }

  pub fn as_str(&self) -> &str {
    self.path.as_str()
  }
}
