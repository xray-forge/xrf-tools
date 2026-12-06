use serde::Serialize;
use xrf_game_objects::ObjectId;

use crate::read::game_id_number::GameIdNumber;

/// Online object near the player: identity, distance in metres and the tick it came online.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct GameAlifeNearObject {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub section: String,
  pub name: String,
  #[serde(rename = "distanceM")]
  pub distance: f32,
  #[serde(rename = "onlineSinceTick")]
  pub since: u64,
}
