/// What a load the server began does, which its view shows it by and a failure is told by.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameLoadKind {
  /// Opens a new game, a save opened from its spawn included: one that fails leaves no game.
  Opening,
  /// Moves the game played to another level: one that fails leaves it on its level.
  Travel,
  /// Puts a save in place of the game played: one that fails leaves the game as it was, its asker answered why.
  Restore,
}
