use xrf_game_alife::AlifeStatus;

use crate::read::alife::game_alife_lists::GameAlifeLists;

/// A-Life read result: status and nearest lists; lists are `None` without a player record.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameAlifeReport {
  pub status: AlifeStatus,
  pub lists: Option<GameAlifeLists>,
}

impl GameAlifeReport {
  /// Reason the lists are absent without a player record.
  pub(crate) const NO_PLAYER: &'static str = "No list: the registry holds no record of the player to measure from";
}
