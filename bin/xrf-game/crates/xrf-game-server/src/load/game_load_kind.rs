/// Kind of a load, which also decides the state a failure leaves.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum GameLoadKind {
  /// Opens a new game, or a save as a new session. A failure leaves no game.
  Opening,
  /// Moves the game to another level. A failure leaves it on its level.
  Travel,
  /// Moves the game to a level still held while it plays on, behind a cover instead of a loading view. A failure leaves
  /// it on its level.
  SeamlessTravel,
  /// Restores a save into the running game. A failure leaves the game unchanged and is reported to the caller.
  Restore,
}

impl GameLoadKind {
  /// Returns whether the load holds the loop until it settles, as its loading view covers the game.
  pub fn is_holding(self) -> bool {
    self != Self::SeamlessTravel
  }
}
