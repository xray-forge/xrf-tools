use serde::Serialize;

/// Kind of storage behind a mount.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum XraySourceKind {
  /// Loose files under a directory.
  Directory,
  /// Entries inside a set of archive volumes.
  Archive,
}

impl XraySourceKind {
  /// Returns the kind's name, as it is serialized.
  pub const fn as_str(self) -> &'static str {
    match self {
      Self::Directory => "directory",
      Self::Archive => "archive",
    }
  }
}
