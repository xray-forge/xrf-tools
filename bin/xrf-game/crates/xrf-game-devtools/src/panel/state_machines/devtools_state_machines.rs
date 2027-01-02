use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::graph::devtools_graph::DevtoolsGraph;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Data of the state machine panel, which the game fills from its last reads, and the row clicked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsStateMachines {
  pub answer: DevtoolsAnswerAge,
  pub list: DevtoolsTable,
  /// Name of the state machine shown below the list and where it stands, or why it is not shown.
  pub title: Option<String>,
  /// Graph of the state machine's states and transitions.
  pub graph: DevtoolsGraph,
  /// Target and objectives of the state that a quest is in.
  pub objectives: DevtoolsTable,
  /// Conditions that each transition out of its state still lacks, by the number on its edge.
  pub missing: DevtoolsTable,
  /// Transitions of the state machine, each with the number on its edge.
  pub transitions: DevtoolsTable,
  picked: Option<usize>,
}

impl DevtoolsStateMachines {
  /// Requests the state machine at `row` of the list be shown.
  pub fn pick(&mut self, row: usize) {
    self.picked = Some(row);
  }

  /// Takes the row clicked last since the last take.
  pub fn take_picked(&mut self) -> Option<usize> {
    self.picked.take()
  }
}
