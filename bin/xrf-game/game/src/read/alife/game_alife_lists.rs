use serde::Serialize;

use crate::read::alife::game_alife_near_object::GameAlifeNearObject;
use crate::read::alife::game_alife_near_squad::GameAlifeNearSquad;

/// The A-Life read's lists: the online objects and the squads with members online nearest the player, the nearest
/// first, as many as the read asked.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub(crate) struct GameAlifeLists {
  /// The online objects nearest the player.
  pub objects: Vec<GameAlifeNearObject>,
  /// The squads with members online nearest the player.
  pub squads: Vec<GameAlifeNearSquad>,
}
