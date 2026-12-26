/// Copy made in a build, for the game to write to the clipboard.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayCopy {
  /// A field's selection, copied or cut.
  Text(String),
  /// Copy with nothing selected, which the game may answer, as the console copies its rows.
  Unselected,
}
