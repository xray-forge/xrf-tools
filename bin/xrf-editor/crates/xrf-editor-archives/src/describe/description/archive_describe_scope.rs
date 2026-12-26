use serde::Serialize;

/// Scope that a description's reference lookups searched.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum ArchiveDescribeScope {
  /// Merged name table of the open volumes.
  Volumes { volumes: usize },
  /// Every source of a mounted world, as the engine searches them.
  World,
}
