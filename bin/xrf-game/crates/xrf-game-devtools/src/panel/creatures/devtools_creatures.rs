use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Data of a panel listing creatures as the game fills it from its last read: freshness, summary, the creatures nearest
/// the player, and the rows clicked. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsCreatures {
  pub answer: DevtoolsAnswerAge,
  /// The counts of all of them, a line each.
  pub summary: Vec<String>,
  pub nearest: DevtoolsTable,
  asked: Vec<usize>,
}

impl DevtoolsCreatures {
  /// Asks the game to inspect the creature of `row`, by its index in the rows the game last filled.
  pub fn ask(&mut self, row: usize) {
    self.asked.push(row);
  }

  /// Takes the rows clicked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.asked)
  }
}
