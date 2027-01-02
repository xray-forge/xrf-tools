use xrf_game_console::ConsoleAnswer;
use xrf_game_loop::LoopStepper;
use xrf_game_script::{DeclaredStateMachine, StateMachineDefinitions, StateMachineForm};
use xrf_game_state::GameState;

use crate::read::alife::game_alife_read::GameAlifeRead;
use crate::read::game_read::GameRead;
use crate::read::logic::state_machine::game_state_machine_list_report::GameStateMachineListReport;
use crate::read::logic::state_machine::game_state_machine_list_row::GameStateMachineListRow;
use crate::read::logic::state_machine::game_state_machine_reading::GameStateMachineReading;

/// Read of the state machines, or of the quests among them alone, whose names contain `text`, or of every one without
/// it, at most `rows`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameStateMachineListRead {
  pub text: Option<String>,
  pub rows: usize,
  pub is_of_quests: bool,
}

impl GameStateMachineListRead {
  /// Default number of rows.
  pub const ROWS: usize = GameAlifeRead::PANEL.rows;
}

impl GameRead for GameStateMachineListRead {
  type Report = GameStateMachineListReport;

  fn read(self, stepper: &LoopStepper<GameState>) -> GameStateMachineListReport {
    let definitions: &StateMachineDefinitions = &stepper.get_state().static_data.state_machines;
    let text: &str = self.text.as_deref().unwrap_or_default();
    let is_listed = |declared: &DeclaredStateMachine| !self.is_of_quests || declared.form == StateMachineForm::Quest;
    let mut rows: Vec<GameStateMachineListRow> = definitions
      .iter()
      .filter(|(_, declared)| is_listed(declared) && declared.name.contains(text))
      .flat_map(|(id, declared)| GameStateMachineReading::list_rows(stepper, id, declared))
      .collect();
    let more_matched: usize = rows.len().saturating_sub(self.rows);

    // Stable, so each group stays in name order.
    rows.sort_by_key(|row| (row.state.is_none() || row.is_waiting(), row.is_finished));
    rows.truncate(self.rows);

    GameStateMachineListReport {
      state_machines: rows,
      more_matched,
      declared: definitions.iter().filter(|(_, declared)| is_listed(declared)).count(),
      is_of_quests: self.is_of_quests,
    }
  }

  fn describe(report: GameStateMachineListReport) -> ConsoleAnswer {
    ConsoleAnswer::succeed(report.describe())
  }
}
