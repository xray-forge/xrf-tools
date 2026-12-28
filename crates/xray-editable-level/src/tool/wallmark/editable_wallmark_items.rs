/// Decal chunk of the wall mark tool a decal is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EditableWallmarkItems {
  /// `WM_CHUNK_ITEMS`, whose decals store no size or turn.
  Old,
  /// `WM_CHUNK_ITEMS2`, whose decals store their size and turn.
  Current,
}
