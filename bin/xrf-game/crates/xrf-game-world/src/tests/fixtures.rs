use xray_spawn::{ClsId, SpawnId};
use xrf_game_objects::{ObjectRecord, ObjectSwitching};
use xrf_math::glam::Vec3;

/// Creates a stalker record at the origin, off the graphs.
pub(crate) fn record() -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker_0001"),
    class: ClsId::AiStlS,
    position: Vec3::ZERO,
    direction: Vec3::Z,
    game_vertex: None,
    level_vertex: None,
    story_id: None,
    spawn_id: SpawnId(0),
    switching: ObjectSwitching::ByDistance,
  }
}
