use xrf_game_contract::MovementHeading;

use crate::save::game_save_load_report::GameSaveLoadReport;

/// Save the loop restored into its state.
#[derive(Debug)]
pub(crate) struct GameSaveRestored {
  /// Report of the load.
  pub(crate) loaded: GameSaveLoadReport,
  /// Heading of the loaded player.
  pub(crate) heading: MovementHeading,
}
