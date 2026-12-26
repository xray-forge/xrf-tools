use std::fmt::{Display, Formatter, Result as FmtResult};
use std::path::Path;

use xrf_error::{XrfError, XrfResult};

use crate::host_path::HostNameFault;

/// File name taken from data, spelled as authored, that cannot leave the directory it is joined to.
///
/// The same names are refused on every host, because a name that is harmless on Linux, such as `..\outside` or
/// `C:\outside`, can escape on Windows. Windows also redirects device names and drops a closing dot or space without an
/// error.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct HostFileName(String);

impl HostFileName {
  /// Validates `name` as one file name; `what` names the value in the error.
  ///
  /// # Errors
  ///
  /// Returns an invalid error when the name is empty, `.` or `..`, holds a separator or a colon, names a Windows device
  /// with or without an extension (`NUL`, `com1.ltx`), or ends in a dot or a space.
  pub fn new(name: &str, what: &str) -> XrfResult<Self> {
    HostNameFault::check(name).map_err(|fault| XrfError::invalid(format!("{what} '{name}' {fault}")))?;

    Ok(Self(name.to_string()))
  }

  /// Returns the name with `.extension` appended. The extension is not validated, so never take it from data.
  pub fn with_extension(&self, extension: &str) -> Self {
    let name: String = format!("{}.{extension}", self.0);

    debug_assert!(
      HostNameFault::check(&name).is_ok(),
      "extension '{extension}' is not part of one file name"
    );

    Self(name)
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl AsRef<Path> for HostFileName {
  fn as_ref(&self) -> &Path {
    Path::new(&self.0)
  }
}

impl Display for HostFileName {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(&self.0)
  }
}

#[cfg(test)]
mod tests {
  use xrf_error::XrfError;

  use super::HostFileName;

  #[test]
  fn keeps_a_file_name_as_authored() {
    for name in [
      "gamedata",
      "levels.part2",
      "weapons-v1",
      "ui_inGame2_PDA",
      "wpn_ak74 (old)",
      "...dds",
    ] {
      assert_eq!(HostFileName::new(name, "Name").expect("one file name").as_str(), name);
    }
  }

  #[test]
  fn says_which_value_was_refused_and_why() {
    for (name, message) in [
      (
        "C:\\outside",
        "Sprite 'C:\\outside' must be a single file name, without a separator, a drive, or a traversal",
      ),
      (
        "nul.dds",
        "Sprite 'nul.dds' must not be a name Windows reserves for a device",
      ),
      (
        "icon.",
        "Sprite 'icon.' must not end in a dot or a space, which Windows drops",
      ),
    ] {
      let error: XrfError = HostFileName::new(name, "Sprite").expect_err("a refused name");

      assert!(error.to_string().ends_with(message), "{error}");
    }
  }

  #[test]
  fn appends_an_extension() {
    assert_eq!(
      HostFileName::new("wpn_ak74", "Name")
        .expect("one file name")
        .with_extension("dds")
        .as_str(),
      "wpn_ak74.dds"
    );
  }
}
