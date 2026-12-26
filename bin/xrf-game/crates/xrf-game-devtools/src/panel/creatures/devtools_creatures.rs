use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Data of a panel that lists creatures, which the game fills from its last read, and the rows clicked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsCreatures {
  pub answer: DevtoolsAnswerAge,
  /// Totals over all the creatures, one per line.
  pub summary: Vec<String>,
  pub nearest: DevtoolsTable,
  asked: Vec<usize>,
}

impl DevtoolsCreatures {
  /// Requests an inspection of the creature at `row`, an index in the rows the game last filled.
  pub fn ask(&mut self, row: usize) {
    self.asked.push(row);
  }

  /// Takes the rows clicked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<usize> {
    std::mem::take(&mut self.asked)
  }
}
