use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Creature paths panel data as the game fills it from its last read: freshness, summary, the creatures sent somewhere
/// nearest the player, and the rows clicked. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsPaths {
  pub answer: DevtoolsAnswerAge,
  /// How many get on how, and the search queue.
  pub summary: Vec<String>,
  pub creatures: DevtoolsTable,
  asked: Vec<usize>,
}

impl DevtoolsPaths {
  /// Asks the game to inspect the creature of `row`, by its index in the rows the game last filled.
  pub fn ask(&mut self, row: usize) {
    self.asked.push(row);
  }

  /// Takes the rows clicked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.asked)
  }
}
