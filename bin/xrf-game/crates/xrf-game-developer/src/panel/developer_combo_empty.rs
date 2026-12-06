/// Picker display with nothing picked: only the word, or the word also offered first as a choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DeveloperComboEmpty<'a> {
  /// Shown but never pickable; clearing happens elsewhere, such as a Stop button.
  Shown(&'a str),
  /// Shown and offered first as the game's own choice, such as the schedule's pick.
  Offered(&'a str),
}
