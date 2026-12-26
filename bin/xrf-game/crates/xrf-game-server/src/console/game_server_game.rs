use std::sync::Arc;

use xrf_game_loop::GameLoop;
use xrf_game_state::GameState;

use crate::read::events::game_alife_history::GameAlifeHistory;
use crate::save::file::game_save_context::GameSaveContext;

/// Running game lent to one console line.
#[derive(Clone, Copy)]
pub struct GameServerGame<'a> {
  /// Running game loop, which takes commands and answers reads.
  pub game_loop: &'a GameLoop<GameState>,
  /// A-Life events taken from the loop since the game began.
  pub alife_history: &'a GameAlifeHistory,
  /// Session context the game's saves are written with.
  pub save_context: &'a Arc<GameSaveContext>,
}
