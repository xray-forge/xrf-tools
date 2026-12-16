use std::sync::Arc;

use xrf_game_loop::GameLoop;
use xrf_game_state::GameState;

use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::save::file::game_save_context::GameSaveContext;

/// The running game's simulation lent to one line of the server's commands: its loop, the A-Life history it keeps
/// beside it and the session's context its saves are written in (`GameSimulation::lend_console`).
#[derive(Clone, Copy)]
pub struct GameServerGame<'a> {
  /// Running game loop, which commands are sent to and reads are asked of.
  pub game_loop: &'a GameLoop<GameState>,
  /// A-Life events the simulation took from the loop since the game began.
  pub alife_history: &'a GameAlifeHistory,
  /// The session's context a save of it is written in.
  pub save_context: &'a Arc<GameSaveContext>,
}
