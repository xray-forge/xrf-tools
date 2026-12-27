use serde::Serialize;

use crate::read::logic::state_machine::game_state_machine_list_row::GameStateMachineListRow;

/// State machines asked for: those running, then the finished, then those not started, each by name.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStateMachineListReport {
  pub state_machines: Vec<GameStateMachineListRow>,
  /// Number that matched and are not listed.
  pub more_matched: usize,
  /// Number of state machines the game has.
  pub declared: usize,
}

impl GameStateMachineListReport {
  /// Describes one state machine per line, then the number not listed.
  pub(crate) fn describe(&self) -> Vec<String> {
    if self.state_machines.is_empty() {
      return vec![format!("None of the {} declared state machines", self.declared)];
    }

    let names: usize = self
      .state_machines
      .iter()
      .map(|row| row.name.len())
      .max()
      .unwrap_or_default();
    let mut lines: Vec<String> = self
      .state_machines
      .iter()
      .map(|row| format!("{:names$}  {}", row.name, row.describe()))
      .collect();

    if self.more_matched > 0 {
      lines.push(format!("{} more state machines", self.more_matched));
    }

    lines
  }
}
