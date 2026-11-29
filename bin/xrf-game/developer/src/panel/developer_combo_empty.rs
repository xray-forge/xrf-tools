/// What a panel's list shows while nothing is picked: only the word, or the word offered first as a choice of its own.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DeveloperComboEmpty<'a> {
  /// Shown, never picked: nothing picked is reached some other way (a Stop button).
  Shown(&'a str),
  /// Shown and offered first, as the game's own choice (the schedule's pick).
  Offered(&'a str),
}
