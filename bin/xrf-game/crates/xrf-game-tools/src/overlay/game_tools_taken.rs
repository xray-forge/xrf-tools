/// Result of offering a platform event to the tools' keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameToolsTaken {
  /// Not a tools key; the game reads the event.
  Passed,
  /// Kept from the game: the drawer opened or shut, or a tools key was repeated or released.
  Kept,
  /// Tools key pressed: tools mode must switch, and the event is kept from the game.
  ToolsAsked,
}
