use serde::Serialize;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;

/// What the A-Life panel shows, as an agent reads it from one A-Life read's report: where A-Life stands, and the online
/// objects and squads nearest the player as the panel lists them, empty with the reason where none could be measured.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeReading {
  /// Where A-Life stands.
  pub status: GameAlifeStatusReading,
  /// The lists, empty where the registry holds no record of the player to measure from.
  pub lists: GameAlifeLists,
  /// Why the lists are empty for want of a player, null where they were measured.
  pub lists_absent: Option<&'static str>,
}

impl GameAlifeReading {
  /// The reading of `report`.
  pub(crate) fn of(report: &GameAlifeReport) -> Self {
    Self {
      status: GameAlifeStatusReading::of(&report.status),
      lists: report.lists.clone().unwrap_or_default(),
      lists_absent: report.lists.is_none().then_some(GameAlifeReport::NO_PLAYER),
    }
  }
}
