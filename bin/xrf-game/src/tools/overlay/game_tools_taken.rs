/// What the tools' keys made of one platform event, leaving the game what is the game's to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameToolsTaken {
  /// Not one of the tools' keys: the game reads it on.
  Passed,
  /// Kept from the game, the tools' alone: the drawer opened or shut, or a tools' key repeated or let go.
  Kept,
  /// The tools key, asking tools mode switched; kept from the game.
  ToolsAsked,
  /// The pause key, asking the pause switched; kept from the game.
  PauseAsked,
}
