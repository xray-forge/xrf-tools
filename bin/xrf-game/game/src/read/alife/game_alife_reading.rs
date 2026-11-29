use serde::Serialize;

use crate::read::alife::game_alife_lists::GameAlifeLists;
use crate::read::alife::game_alife_report::GameAlifeReport;
use crate::read::alife::game_alife_status_reading::GameAlifeStatusReading;

/// What the A-Life panel shows, as an agent reads it from one A-Life read's report: where A-Life stands, and the online
/// objects and squads nearest the player as the panel lists them, or why there are none.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeReading<'a> {
  pub status: GameAlifeStatusReading,
  /// The lists, none where the registry holds no record of the player to measure from.
  pub lists: Option<&'a GameAlifeLists>,
  /// Why the lists are none, none where they were read.
  #[serde(skip_serializing_if = "Option::is_none")]
  pub unmeasured: Option<&'static str>,
}

impl<'a> GameAlifeReading<'a> {
  /// The reading of `report`.
  pub(crate) fn of(report: &'a GameAlifeReport) -> Self {
    Self {
      status: GameAlifeStatusReading::of(&report.status),
      lists: report.lists.as_ref(),
      unmeasured: report.lists.is_none().then_some(GameAlifeReport::NO_PLAYER),
    }
  }
}
