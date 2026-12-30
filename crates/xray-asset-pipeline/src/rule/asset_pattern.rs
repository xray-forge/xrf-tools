use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_text::Wildcard;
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
  /// Returns whether the pattern names the file or directory at `path`.
  pub fn matches(&self, path: &XrayLogicalPath) -> bool {
    let pattern: &str = self.path.as_str();

    if pattern.contains(Wildcard::ANY) {
      Wildcard::matches(path.as_str(), pattern)
    } else {
      XrayLogicalPath::is_component_prefix(path.as_str(), pattern)
    }
  }
}

impl FromStr for AssetPattern {
  type Err = XrfError;

  /// Reads a pattern, with either separator and in any case.
  fn from_str(text: &str) -> XrfResult<Self> {
    let is_wildcard_misplaced: bool = text
      .split_once(Wildcard::ANY)
      .is_some_and(|(_, end)| end.contains([Wildcard::ANY, '/', '\\']));

    if is_wildcard_misplaced || text.contains(Wildcard::ONE) || text.ends_with(['/', '\\']) {
      return Err(XrfError::invalid(format!(
        "'{text}' names no files: give a file or a directory, with at most one * in its last name for any text and no ?"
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
