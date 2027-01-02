use serde::Serialize;

use crate::function::action::game_action_call::GameActionCall;
use crate::logic::quest::declared_objective::DeclaredObjective;
use crate::logic::quest::quest_reward::QuestReward;
use crate::logic::quest::quest_target::QuestTarget;

/// State of a state machine.
#[derive(Debug, Serialize)]
pub struct DeclaredState {
  pub name: String,
  /// Actions run each time it is entered, in order.
  pub enter: Vec<GameActionCall>,
  /// Whether the state machine is finished here.
  pub is_final: bool,
  /// What a quest pays as it enters the state, unless the transition has rewards of its own.
  pub rewards: Vec<QuestReward>,
  /// Object that a quest leads the player to in it.
  pub target: Option<QuestTarget>,
  /// Objectives of a quest in it, as written.
  pub objectives: Vec<DeclaredObjective>,
}
