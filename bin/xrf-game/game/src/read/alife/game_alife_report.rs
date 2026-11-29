use xrf_game_alife::AlifeStatus;

use crate::read::alife::game_alife_lists::GameAlifeLists;

/// What the A-Life read copies: where A-Life stands, and its lists of what is nearest the player; none where the
/// registry holds no record of the player, so nothing can be measured from it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameAlifeReport {
  pub status: AlifeStatus,
  pub lists: Option<GameAlifeLists>,
}

impl GameAlifeReport {
  /// Why the lists are none where the registry holds no record of the player.
  pub(crate) const NO_PLAYER: &'static str = "No list: the registry holds no record of the player to measure from";
}
