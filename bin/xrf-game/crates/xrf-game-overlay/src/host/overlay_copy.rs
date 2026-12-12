/// What a copy left for the game to write to the clipboard after a build.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum OverlayCopy {
  /// A field's selection, copied or cut.
  Text(String),
  /// A copy asked with nothing selected, which the owner of what shows may answer, as the console copies its rows.
  Unselected,
}
