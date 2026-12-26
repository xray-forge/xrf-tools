use serde::Serialize;

/// Kind of a path on disk.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum PathKind {
  Missing,
  File,
  Directory,
}
