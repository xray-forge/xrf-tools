/// A player's screen taking clicks over the game, one at a time, as X-Ray's actor menu shows one mode at a time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GameScreen {
  /// The player's own inventory, opened by its `inventory` key.
  Inventory,
}
