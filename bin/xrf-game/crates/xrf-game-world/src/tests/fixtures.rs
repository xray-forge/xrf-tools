use xray_spawn::ClsId;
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
    placement: None,
    story_id: None,
    switching: ObjectSwitching::ByDistance,
  }
}
