use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::record::object_record::ObjectRecord;
use crate::record::object_switching::ObjectSwitching;

/// A stalker's record at the origin, on game vertex 1 and level vertex 2.
pub(crate) fn record() -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker_0001"),
    class: ClsId::AiStlS,
    position: Vec3::ZERO,
    direction: Vec3::Z,
    game_vertex: Some(1),
    level_vertex: Some(2),
    story_id: None,
    spawn_id: 0,
    switching: ObjectSwitching::ByDistance,
  }
}
