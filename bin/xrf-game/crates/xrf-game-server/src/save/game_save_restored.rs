use xrf_game_contract::MovementHeading;

use crate::save::game_save_load_report::GameSaveLoadReport;

/// A save the loop put in place of its state: what the load says of it, with where the player faces and how many
/// levels the game entered before the one it stands on, which the server takes over from the loaded state.
#[derive(Debug)]
pub(crate) struct GameSaveRestored {
  /// What the load says of the save.
  pub(crate) loaded: GameSaveLoadReport,
  /// Where the loaded player faces.
  pub(crate) heading: MovementHeading,
  /// Levels the game entered before the one the save stands on.
  pub(crate) entered: u32,
}
