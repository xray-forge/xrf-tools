use std::fmt::{Display, Formatter, Result as FmtResult};

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

/// A file of a tree as its record names it: the engine's path separated by `/`, as git names the file, so a commit
/// guard compares the two as they are.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct RecordPath(String);

impl RecordPath {
  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl From<&XrayLogicalPath> for RecordPath {
  fn from(path: &XrayLogicalPath) -> Self {
    Self(path.as_str().replace('\\', "/"))
  }
}

impl From<&RecordPath> for XrayLogicalPath {
  fn from(path: &RecordPath) -> Self {
    Self::new(&path.0).expect("a record's path is checked as it is read")
  }
}

impl TryFrom<String> for RecordPath {
  type Error = XrfError;

  /// Refuses a path the engine could not name, or one spelled another way than a record spells it.
  fn try_from(text: String) -> XrfResult<Self> {
    let path: Self = Self::from(&XrayLogicalPath::new(&text)?);

    if path.0 == text {
      Ok(path)
    } else {
      Err(XrfError::invalid(format!(
        "'{text}' is not spelled as a record spells a path: {path}"
      )))
    }
  }
}

impl From<RecordPath> for String {
  fn from(path: RecordPath) -> Self {
    path.0
  }
}

impl Display for RecordPath {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(&self.0)
  }
}
