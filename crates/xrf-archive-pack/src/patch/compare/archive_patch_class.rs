use serde::Serialize;

/// Kind of difference found for one entry.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchivePatchClass {
  /// Only the target has the entry.
  Added,
  /// Both sides have the entry with different payloads, and the patch carries the target's.
  Modified,
}
