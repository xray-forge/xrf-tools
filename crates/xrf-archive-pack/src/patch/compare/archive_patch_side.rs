use serde::Serialize;

/// Origin and size of an entry on one side of a comparison.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchivePatchSide {
  /// Index into [`crate::ArchivePatchResult::origins`]. A path on every side would be most of a large report.
  pub origin: u32,
  /// Unpacked payload size in bytes, from the name table of an archive or the metadata of a loose file.
  pub size: u64,
}
