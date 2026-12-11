use std::fmt::{Display, Formatter, Result as FmtResult};
use std::str::FromStr;

use serde::{Deserialize, Serialize};
use xrf_error::{XrfError, XrfResult};
use xrf_vfs::XrayLogicalPath;

/// Files a seed leaves out on purpose: a file, or a directory with everything below it, its last name ending in `*` for
/// every name starting so, such as `levels/mp_*`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct AssetExclusion {
  /// The path without its wildcard.
  path: XrayLogicalPath,
  is_prefix: bool,
}

impl AssetExclusion {
  const WILDCARD: char = '*';

  /// Whether the file at `path` is left out.
  pub fn matches(&self, path: &XrayLogicalPath) -> bool {
    if self.is_prefix {
      path.as_str().starts_with(self.path.as_str())
    } else {
      XrayLogicalPath::is_component_prefix(path.as_str(), self.path.as_str())
    }
  }
}

impl FromStr for AssetExclusion {
  type Err = XrfError;

  /// Reads an exclusion, its path in either separator and any case.
  fn from_str(text: &str) -> XrfResult<Self> {
    let path: &str = text.strip_suffix(Self::WILDCARD).unwrap_or(text);

    if path.contains(Self::WILDCARD) || path.ends_with(['/', '\\']) {
      return Err(XrfError::invalid(format!(
        "'{text}' is not an exclusion: name a file or a directory, its last name ending in * for every name starting so"
      )));
    }

    Ok(Self {
      path: XrayLogicalPath::new(path)?,
      is_prefix: path.len() < text.len(),
    })
  }
}

impl TryFrom<String> for AssetExclusion {
  type Error = XrfError;

  fn try_from(text: String) -> XrfResult<Self> {
    text.parse()
  }
}

impl From<AssetExclusion> for String {
  fn from(exclusion: AssetExclusion) -> Self {
    exclusion.to_string()
  }
}

impl Display for AssetExclusion {
  /// The spelling a record keeps: lower case and separated by `/`, as git names files.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    write!(formatter, "{}", self.path.as_str().replace('\\', "/"))?;

    if self.is_prefix {
      write!(formatter, "{}", Self::WILDCARD)?;
    }

    Ok(())
  }
}
