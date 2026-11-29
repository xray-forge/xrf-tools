use serde::Serialize;

use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;

/// The A-Life read's lists: the online objects and the squads with members online nearest the player, the nearest
/// first, as many as the read asked.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct GameAlifeLists {
  pub objects: Vec<GameAlifeNearObject>,
  pub squads: Vec<GameAlifeNearSquad>,
}
