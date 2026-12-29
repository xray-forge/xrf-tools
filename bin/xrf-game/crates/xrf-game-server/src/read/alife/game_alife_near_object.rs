use serde::Serialize;
use xrf_game_objects::{EntityName, ObjectId};

use crate::read::game_id_number::GameIdNumber;

/// Online object near the player, with the tick it came online.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeNearObject {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub entity: EntityName,
  pub name: String,
  #[serde(rename = "distanceM")]
  pub distance: f32,
  #[serde(rename = "onlineSinceTick")]
  pub since: u64,
}
