use crate::panel::alife::developer_alife_request::DeveloperAlifeRequest;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::table::developer_table::DeveloperTable;

/// A-Life panel data as the game fills it from its last read: freshness, status, last update, online objects and
/// nearest squads, the newest-first event history, and row inspection requests. Plain data without egui types.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeveloperAlife {
  pub answer: DeveloperAnswerAge,
  /// A-Life status lines: counts and distances.
  pub status: Vec<String>,
  /// Last update lines: switch sweep and schedule, with their ticks.
  pub update: Vec<String>,
  /// Reason the lists are empty when they could not be read.
  pub unmeasured: Option<String>,
  pub objects: DeveloperTable,
  pub squads: DeveloperTable,
  /// A-Life events, newest first.
  pub events: DeveloperTable,
  asked: Vec<DeveloperAlifeRequest>,
}

impl DeveloperAlife {
  /// Queues `ask` for the game.
  pub fn ask(&mut self, ask: DeveloperAlifeRequest) {
    self.asked.push(ask);
  }

  /// Takes the panel's requests since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<DeveloperAlifeRequest> {
    std::mem::take(&mut self.asked)
  }
}
