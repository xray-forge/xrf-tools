use serde::Serialize;

/// Unit of a scope's counts, so a reader can format bytes and items differently.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ProgressUnit {
  /// Files, entries, checks or other discrete things.
  #[default]
  Items,
  /// Bytes, for work whose entries differ too much in size to count.
  Bytes,
}
