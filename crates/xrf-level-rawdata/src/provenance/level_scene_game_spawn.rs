use serde::{Deserialize, Serialize};

use crate::provenance::level_scene_disagreement::LevelSceneDisagreement;
use crate::provenance::level_scene_update_packet::LevelSceneUpdatePacket;

/// Game spawn that replaced the entities of `level.spawn`, with its disagreements and what the scene cannot carry.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSceneGameSpawn {
  /// File name, such as `all.spawn`.
  pub file: String,
  /// `ContentKey` digest in lowercase hex.
  pub digest: String,
  /// Number of its objects on the level; zero when it does not hold the level, whose entities then come from
  /// `level.spawn`.
  pub objects: usize,
  /// Number of objects in the whole spawn that did not read, whatever level they are on.
  pub unread: usize,
  pub disagreements: Vec<LevelSceneDisagreement>,
  pub update_packets: Vec<LevelSceneUpdatePacket>,
}
