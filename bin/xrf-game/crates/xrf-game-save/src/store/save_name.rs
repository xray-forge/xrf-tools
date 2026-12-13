use std::fmt::{self, Display, Formatter};

use xrf_error::{XrfError, XrfResult};
use xrf_fs::HostFileName;

/// A save's name, its file's name without the extension: one file name that cannot leave the saves directory or pass
/// for a staged write's hidden sibling.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct SaveName(HostFileName);

impl SaveName {
  /// Names a quick-save; `number` counts from 1.
  pub fn quick(number: usize) -> Self {
    Self(HostFileName::new(&format!("quicksave_{number}"), "quick-save").unwrap_or_else(|_| unreachable!()))
  }

  /// Validates a save's name, as a player typed it or a file in the saves directory carries it.
  ///
  /// # Errors
  ///
  /// When it is not one file name, as [`HostFileName::new`] refuses, or starts with a dot.
  pub fn new(name: &str) -> XrfResult<Self> {
    if name.starts_with('.') {
      return Err(XrfError::invalid(format!(
        "Save name '{name}' starts with a dot, which hides a file"
      )));
    }

    Ok(Self(HostFileName::new(name, "Save name")?))
  }

  pub fn as_str(&self) -> &str {
    self.0.as_str()
  }

  /// Its file's name with `extension`.
  pub(crate) fn with_extension(&self, extension: &str) -> HostFileName {
    self.0.with_extension(extension)
  }
}

impl Display for SaveName {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    formatter.write_str(self.as_str())
  }
}
