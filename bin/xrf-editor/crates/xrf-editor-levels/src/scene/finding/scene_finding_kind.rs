use serde::Serialize;

/// Reason the Level Editor would skip or refuse one part of a scene it still opens.
///
/// A part carrying another scene's GUID is not listed here, because it refuses the whole scene.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SceneFindingKind {
  /// File does not read as a part, or its content does not read as its tool's.
  Unreadable,
  /// Tool version in the part's `[main]` is not the one its tool reads.
  WrongVersion,
  /// Part is saved as another tool's class, or holds an object of another class.
  ForeignClass,
}
