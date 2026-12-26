use serde::Serialize;

use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;

/// Online objects and squads nearest the player, nearest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct GameAlifeLists {
  /// Nearest online objects.
  pub objects: Vec<GameAlifeNearObject>,
  /// Nearest squads with online members.
  pub squads: Vec<GameAlifeNearSquad>,
}
