use crate::panel::alife::devtools_alife_request::DevtoolsAlifeRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::table::devtools_table::DevtoolsTable;

/// A-Life panel data as the game fills it from its last read: freshness, status, last update, online objects and
/// nearest squads, the newest-first event history, and row inspection requests. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsAlife {
  pub answer: DevtoolsAnswerAge,
  /// A-Life status lines: counts and distances.
  pub status: Vec<String>,
  /// Last update lines: switch sweep and schedule, with their ticks.
  pub update: Vec<String>,
  /// Reason the lists are empty when they could not be read.
  pub unmeasured: Option<String>,
  pub objects: DevtoolsTable,
  pub squads: DevtoolsTable,
  /// A-Life events, newest first.
  pub events: DevtoolsTable,
  asked: Vec<DevtoolsAlifeRequest>,
}

impl DevtoolsAlife {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DevtoolsAlifeRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsAlifeRequest> {
    std::mem::take(&mut self.asked)
  }
}
