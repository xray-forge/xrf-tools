use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

/// Files of a gamedata named at once: a file, or a directory with everything below it. One `*` in the last name stands
/// for any text, separators included, so `levels/mp_*` names every file of those levels and `shaders/r3/*.ps` each
/// program below `r3`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AssetPattern {
  path: XrayLogicalPath,
}

impl AssetPattern {
  const WILDCARD: char = '*';

  /// Whether the file or directory at `path` is one of those named.
  pub fn matches(&self, path: &XrayLogicalPath) -> bool {
    match self.path.as_str().split_once(Self::WILDCARD) {
      Some((start, end)) => path
        .as_str()
        .strip_prefix(start)
        .is_some_and(|rest| rest.ends_with(end)),
      None => XrayLogicalPath::is_component_prefix(path.as_str(), self.path.as_str()),
    }
  }
}

impl FromStr for AssetPattern {
  type Err = XrfError;

  /// Reads a pattern, its path in either separator and any case.
  fn from_str(text: &str) -> XrfResult<Self> {
    let is_wildcard_misplaced: bool = text
      .split_once(Self::WILDCARD)
      .is_some_and(|(_, end)| end.contains([Self::WILDCARD, '/', '\\']));

    if is_wildcard_misplaced || text.ends_with(['/', '\\']) {
      return Err(XrfError::invalid(format!(
        "'{text}' names no files: give a file or a directory, with at most one * in its last name for any text"
      )));
    }

    Ok(Self {
      path: XrayLogicalPath::new(text)?,
    })
  }
}

impl TryFrom<String> for AssetPattern {
  type Error = XrfError;

  fn try_from(text: String) -> XrfResult<Self> {
    text.parse()
  }
}

impl From<AssetPattern> for String {
  fn from(pattern: AssetPattern) -> Self {
    pattern.to_string()
  }
}

impl Display for AssetPattern {
  /// The spelling a record keeps: lower case and separated by `/`, as git names files.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(&self.path.as_str().replace('\\', "/"))
  }
}
