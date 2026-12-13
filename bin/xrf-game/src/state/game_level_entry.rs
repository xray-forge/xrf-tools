use crate::state::game_level_state::GameLevelState;

/// Level the game moves to, built beside the running game and handed to the loop whole: its state, whose name a
/// recording keeps the change by. Where the player arrives on it is the loop's to find as it enters
/// (`GameState::apply`).
#[derive(Debug)]
pub struct GameLevelEntry {
  pub level: GameLevelState,
}
