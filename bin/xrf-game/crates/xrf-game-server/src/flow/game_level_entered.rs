/// A level the loop's latest frame stands on that is not the game's level, as a replay enters one inside the loop.
#[derive(Debug)]
pub struct GameLevelEntered {
  /// The game graph's name of the level.
  pub name: String,
  /// Levels that came before it.
  pub entered: u32,
}
