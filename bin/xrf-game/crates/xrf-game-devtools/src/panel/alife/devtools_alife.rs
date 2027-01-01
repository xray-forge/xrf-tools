use crate::panel::alife::devtools_alife_request::DevtoolsAlifeRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::table::devtools_table::DevtoolsTable;

/// Data of the A-Life panel, which the game fills from its last read, and the inspection requests of clicked rows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DevtoolsAlife {
  pub answer: DevtoolsAnswerAge,
  /// A-Life status lines: counts and distances.
  pub status: Vec<String>,
  /// Lines of the last update: the switch sweep and the schedule, with their ticks.
  pub update: Vec<String>,
  /// Reason the lists could not be read, if so.
  pub unmeasured: Option<String>,
  pub objects: DevtoolsTable,
  pub squads: DevtoolsTable,
  /// A-Life events, newest first.
  pub events: DevtoolsTable,
  asked: Vec<DevtoolsAlifeRequest>,
}

impl DevtoolsAlife {
  /// Queues `request` for the game.
  pub fn ask(&mut self, request: DevtoolsAlifeRequest) {
    self.asked.push(request);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DevtoolsAlifeRequest> {
    std::mem::take(&mut self.asked)
  }
}
