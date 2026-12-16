use xrf_game_contract::MovementHeading;

use crate::save::game_save_loaded::GameSaveLoaded;

/// A save the loop put in place of its state: what the load says of it, with where the player faces and how many
/// levels the game entered before the one it stands on, which play takes over from the loaded state.
#[derive(Debug)]
pub struct GameSaveRestored {
  /// What the load says of the save.
  pub loaded: GameSaveLoaded,
  /// Where the loaded player faces.
  pub heading: MovementHeading,
  /// Levels the game entered before the one the save stands on.
  pub entered: u32,
}
