use serde::Serialize;

/// Whether the browsed subject holds a referenced file.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ArchiveReferenceStatus {
  Present,
  Absent,
  Unknown,
}
