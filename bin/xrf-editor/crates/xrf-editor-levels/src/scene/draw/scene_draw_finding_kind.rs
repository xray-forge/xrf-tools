use serde::Serialize;

/// Reason a scene object is not drawn.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) enum SceneDrawFindingKind {
  /// Reference names no `.object` in the scene's objects roots.
  Missing,
  /// The `.object` was found but does not read.
  Unreadable,
}
