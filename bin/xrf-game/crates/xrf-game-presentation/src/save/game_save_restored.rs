use xrf_game_contract::MovementHeading;

use crate::save::game_save_loaded::GameSaveLoaded;

/// A save the loop put in place of its state: what the load says of it, with where the player faces and how many
/// levels the game entered before the one it stands on, which presentation takes over from the loaded state.
#[derive(Debug)]
pub(crate) struct GameSaveRestored {
  pub(crate) loaded: GameSaveLoaded,
  pub(crate) heading: MovementHeading,
  pub(crate) entered: u32,
}
