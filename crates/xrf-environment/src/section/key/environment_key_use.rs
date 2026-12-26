use serde::Serialize;

use crate::section::key::environment_default::EnvironmentDefault;

/// Whether one engine reads a key, and what it holds when a section does not write it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(tag = "use", content = "default", rename_all = "camelCase")]
pub enum EnvironmentKeyUse {
  /// Read with `r_*`: the engine refuses the section without it. The default is for showing such a section anyway.
  Required(EnvironmentDefault),
  /// Read where written, the default otherwise.
  Optional(EnvironmentDefault),
  /// Required only because of another key of the section, which the section's reader decides.
  Conditional(EnvironmentDefault),
  /// Not read at all by this engine; kept as written.
  Unread,
}

impl EnvironmentKeyUse {
  /// Returns the value the engine holds for an unwritten key, or `None` where it does not read the key.
  pub fn get_default(self) -> Option<EnvironmentDefault> {
    match self {
      Self::Required(default) | Self::Optional(default) | Self::Conditional(default) => Some(default),
      Self::Unread => None,
    }
  }

  /// Returns whether this engine reads the key.
  pub fn is_read(self) -> bool {
    !matches!(self, Self::Unread)
  }
}
