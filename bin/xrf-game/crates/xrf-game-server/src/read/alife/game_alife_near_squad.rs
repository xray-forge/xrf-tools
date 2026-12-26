use serde::Serialize;
use xrf_game_objects::ObjectId;

use crate::read::game_id_number::GameIdNumber;

/// Squad with online members near the player. Its distance is that of its nearest online member.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameAlifeNearSquad {
  #[serde(serialize_with = "GameIdNumber::serialize")]
  pub id: ObjectId,
  pub name: String,
  pub online: usize,
  pub members: usize,
  /// Assigned smart terrain name, if any.
  pub smart: Option<String>,
  #[serde(rename = "distanceM")]
  pub distance: f32,
}
