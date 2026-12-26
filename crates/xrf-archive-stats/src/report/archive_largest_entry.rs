use serde::Serialize;

/// One of the largest files.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveLargestEntry {
  /// Engine path of the file.
  pub name: String,
  /// Unpacked bytes.
  pub size_real: u64,
  /// Stored bytes, or `None` for a mounted world.
  pub size_compressed: Option<u64>,
}
