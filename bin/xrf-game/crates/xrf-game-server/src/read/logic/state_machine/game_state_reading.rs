use serde::Serialize;

use crate::read::logic::state_machine::game_quest_objective_reading::GameQuestObjectiveReading;
use crate::read::logic::state_machine::game_quest_target_reading::GameQuestTargetReading;

/// State of a state machine as tools show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateReading {
  pub name: String,
  pub is_final: bool,
  /// Whether the state machine is in it.
  pub is_current: bool,
  /// What the player gets as a quest enters it, unless the transition has rewards of its own: `3000 money`.
  pub rewards: Vec<String>,
  /// Actions run as it is entered, as written.
  pub enter: Vec<String>,
  /// Object that a quest leads the player to in it.
  pub target: Option<GameQuestTargetReading>,
  /// Objectives of a quest in it.
  pub objectives: Vec<GameQuestObjectiveReading>,
}
