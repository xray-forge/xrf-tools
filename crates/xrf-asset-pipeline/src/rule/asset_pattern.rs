use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

/// Pattern naming gamedata files: a file, or a directory with everything below it. One `*` in the last name matches any
/// text, separators included, so `levels/mp_*` names every file of those levels and `shaders/r3/*.ps` every `.ps` file
/// below `r3`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AssetPattern {
  path: XrayLogicalPath,
}

impl AssetPattern {
  const WILDCARD: char = '*';

  /// Returns whether the pattern names the file or directory at `path`.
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

  /// Reads a pattern, with either separator and in any case.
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
  /// Writes the spelling that records use: lowercase with `/` separators, as git names files.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    formatter.write_str(&self.path.as_str().replace('\\', "/"))
  }
}
