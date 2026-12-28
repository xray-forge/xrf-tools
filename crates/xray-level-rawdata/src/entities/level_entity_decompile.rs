use xray_editable_level::EditableSpawnPointObject;

use crate::provenance::level_scene_disagreement::LevelSceneDisagreement;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::provenance::level_scene_update_packet::LevelSceneUpdatePacket;

/// Decompiled entities of a level: the spawn points, the entities refused, and for a game spawn, its disagreements with
/// `level.spawn` and the update packets the scene cannot keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LevelEntityDecompile {
  pub entities: Vec<EditableSpawnPointObject>,
  pub findings: Vec<LevelSceneFinding>,
  pub disagreements: Vec<LevelSceneDisagreement>,
  pub update_packets: Vec<LevelSceneUpdatePacket>,
}
