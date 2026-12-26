use std::fmt::{Display, Formatter, Result as FormatResult};
use std::path::PathBuf;

use serde::{Serialize, Serializer};
use xrf_fs::{format_path, format_portable_path};

/// Separator between a volume and the entry inside it.
const ENTRY_SEPARATOR: &str = "::";

/// Location of one side of a collision.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum XrayCollisionSite {
  /// A file on the host filesystem.
  Loose(PathBuf),
  /// Entry in an archive volume's name table.
  Archived {
    /// Volume file holding the entry.
    volume: PathBuf,
    /// Entry name as authored, case included.
    name: String,
  },
}

impl XrayCollisionSite {
  /// Renders the site for a report field, with `/` separators as [`xrf_fs::format_portable_path`] gives.
  pub fn to_portable_string(&self) -> String {
    match self {
      Self::Loose(path) => format_portable_path(path),
      Self::Archived { volume, name } => {
        format!(
          "{}{ENTRY_SEPARATOR}{}",
          format_portable_path(volume),
          name.replace('\\', "/")
        )
      }
    }
  }
}

/// Serializes as the portable string.
impl Serialize for XrayCollisionSite {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&self.to_portable_string())
  }
}

/// Renders the site for display, with native separators.
impl Display for XrayCollisionSite {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FormatResult {
    match self {
      Self::Loose(path) => write!(formatter, "{}", format_path(path)),
      Self::Archived { volume, name } => {
        write!(formatter, "{}{ENTRY_SEPARATOR}{name}", format_path(volume))
      }
    }
  }
}

#[cfg(test)]
mod tests {
  use std::path::PathBuf;

  use serde_json::{Value, json};

  use super::XrayCollisionSite;

  #[test]
  fn portable_strings_do_not_carry_the_host_separator() {
    let site: XrayCollisionSite = XrayCollisionSite::Loose(PathBuf::from("gamedata").join("textures").join("a.dds"));
    let rendered: Value = serde_json::to_value(&site).expect("a serializable site");

    assert_eq!(rendered, json!("gamedata/textures/a.dds"));
  }
}
