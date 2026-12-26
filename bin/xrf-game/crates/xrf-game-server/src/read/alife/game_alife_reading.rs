use serde::Serialize;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;

/// Content of the A-Life panel as agents read it.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeReading {
  /// A-Life status.
  pub(crate) status: GameAlifeStatusReading,
  /// Nearest lists; empty without a player record.
  pub(crate) lists: GameAlifeLists,
  /// Reason the lists are empty without a player record; null when they were measured.
  pub(crate) lists_absent: Option<&'static str>,
}

impl GameAlifeReading {
  /// Creates the reading of `report`.
  pub fn of(report: &GameAlifeReport) -> Self {
    Self {
      status: GameAlifeStatusReading::of(&report.status),
      lists: report.lists.clone().unwrap_or_default(),
      lists_absent: report.lists.is_none().then_some(GameAlifeReport::NO_PLAYER),
    }
  }
}
