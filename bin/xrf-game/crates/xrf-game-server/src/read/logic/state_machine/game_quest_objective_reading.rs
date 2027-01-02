use serde::Serialize;

use crate::read::logic::state_machine::game_quest_target_reading::GameQuestTargetReading;
use crate::read::logic::state_machine::game_transition_reading::GameTransitionReading;

/// Objective of a quest's state, as tools show it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameQuestObjectiveReading {
  pub name: String,
  pub target: Option<GameQuestTargetReading>,
  /// Whether it is done. `false` in a state that the quest is not in.
  pub is_done: bool,
  /// What completes it.
  pub completion: GameTransitionReading,
}

impl GameQuestObjectiveReading {
  /// Describes the objective in a line: `[ ] scanner_1 to zat_place, object 7: if used; used reads false`.
  pub(crate) fn describe(&self) -> String {
    let mark: &str = if self.is_done { "x" } else { " " };
    let target: String = self
      .target
      .as_ref()
      .map(|target| format!(" to {}", target.describe()))
      .unwrap_or_default();
    let missing: Vec<String> = self.completion.list_missing();
    let missing: String = if missing.is_empty() {
      String::new()
    } else {
      format!("; {}", missing.join(", "))
    };

    format!(
      "[{mark}] {}{target}: {}{missing}",
      self.name,
      self.completion.describe_need()
    )
  }
}
