use serde::Serialize;

use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;

/// A-Life read lists: online objects and squads with online members nearest the player, nearest first, up to the
/// requested count.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct GameAlifeLists {
  /// Nearest online objects.
  pub objects: Vec<GameAlifeNearObject>,
  /// Nearest squads with online members.
  pub squads: Vec<GameAlifeNearSquad>,
}
