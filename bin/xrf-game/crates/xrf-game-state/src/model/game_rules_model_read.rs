use xrf_game_loop::LoopModelRead;

use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;

/// Subscribed read of the game's rules, which are their own key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GameRulesModelRead;

impl LoopModelRead<GameState> for GameRulesModelRead {
  type Model = GameRules;
  type Key = GameRules;

  fn find_key(&self, state: &GameState) -> GameRules {
    state.rules.clone()
  }

  fn build(&self, state: &GameState) -> GameRules {
    state.rules.clone()
  }
}
