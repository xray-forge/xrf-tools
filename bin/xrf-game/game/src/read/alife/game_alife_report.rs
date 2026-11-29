use xrf_game_alife::AlifeStatus;

use crate::read::alife::game_alife_lists::GameAlifeLists;

/// What the A-Life read copies: where A-Life stands, and its lists of what is nearest the player; none where the
/// registry holds no record of the player, so nothing can be measured from it.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GameAlifeReport {
  pub status: AlifeStatus,
  pub lists: Option<GameAlifeLists>,
}
