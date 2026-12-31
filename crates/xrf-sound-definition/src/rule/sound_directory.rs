use xrf_error::{XrfError, XrfResult};
use xrf_text::Wildcard;
use xrf_vfs::XrayLogicalPath;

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
  /// Returns an error when `path` is no path or has a `*` or a `?`.
  pub fn new(path: &str) -> XrfResult<Self> {
    if path.contains(Wildcard::ANY) {
      return Err(XrfError::invalid(format!(
        "the directory '{path}' has a *, which only a list of files takes"
      )));
    }

    if path.contains(Wildcard::ONE) {
      return Err(XrfError::invalid(format!(
        "the directory '{path}' has a ?, which no directory has"
      )));
    }

    Ok(Self {
      path: XrayLogicalPath::new(path)?,
    })
  }

  pub fn as_str(&self) -> &str {
    self.path.as_str()
  }

  /// Returns whether `sound`, a normalized path, is in the directory or in one below it.
  pub fn holds(&self, sound: &str) -> bool {
    sound != self.as_str() && XrayLogicalPath::is_component_prefix(sound, self.as_str())
  }
}
