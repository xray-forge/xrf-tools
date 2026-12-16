/// A level the loop's latest frame stands on that is not the game's level, as a replay enters one inside the loop.
#[derive(Debug)]
pub(crate) struct GameLevelEntered {
  /// The game graph's name of the level.
  pub(crate) name: String,
  /// Levels that came before it.
  pub(crate) entered: u32,
}
