/// Whether `import-xray-definitions` writes the tree's models too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GameModelImportMode {
  /// They are written where there are none yet, and the game would read them.
  Auto,
  /// They are written, or the import is refused (`--models`).
  Always,
  /// They are not written (`--no-models`).
  Never,
}
