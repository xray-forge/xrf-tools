use serde::Serialize;

use crate::read::logic::state_machine::game_state_machine_list_row::GameStateMachineListRow;

/// State machines asked for, or quests alone: those running, then the finished, then those not started, each by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineListReport {
  pub state_machines: Vec<GameStateMachineListRow>,
  /// Number that matched and are not listed.
  pub more_matched: usize,
  /// Number of them the game has.
  pub declared: usize,
  /// Whether it is of quests alone.
  #[serde(skip)]
  pub is_of_quests: bool,
}

impl GameStateMachineListReport {
  /// Describes one state machine per line, then the number not listed.
  pub(crate) fn describe(&self) -> Vec<String> {
    let noun: &str = if self.is_of_quests { "quests" } else { "state machines" };

    if self.state_machines.is_empty() {
      return vec![format!("None of the {} declared {noun}", self.declared)];
    }

    let titles: Vec<String> = self
      .state_machines
      .iter()
      .map(GameStateMachineListRow::describe_name)
      .collect();
    let width: usize = titles.iter().map(String::len).max().unwrap_or_default();
    let mut lines: Vec<String> = self
      .state_machines
      .iter()
      .zip(&titles)
      .map(|(row, title)| format!("{title:width$}  {}", row.describe()))
      .collect();

    if self.more_matched > 0 {
      lines.push(format!("{} more {noun}", self.more_matched));
    }

    lines
  }
}
