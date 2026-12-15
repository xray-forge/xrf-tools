use serde::Serialize;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;

/// A-Life panel content as agents read it: status and nearest object and squad lists, empty with a reason when nothing
/// could be measured.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeReading {
  /// A-Life status.
  pub(crate) status: GameAlifeStatusReading,
  /// Lists, empty without a player record.
  pub(crate) lists: GameAlifeLists,
  /// Reason the lists are empty for want of a player; null when measured.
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
