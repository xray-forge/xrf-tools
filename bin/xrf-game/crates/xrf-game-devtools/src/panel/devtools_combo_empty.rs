/// Word that a picker shows with nothing picked, and whether the list offers it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DevtoolsComboEmpty<'a> {
  /// Shown but not in the list; the pick is cleared elsewhere, as by a Stop button.
  Shown(&'a str),
  /// Shown and first in the list, for the game's own choice, such as the schedule's.
  Offered(&'a str),
}
