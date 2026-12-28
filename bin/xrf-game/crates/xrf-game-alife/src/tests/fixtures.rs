use std::sync::LazyLock;

use xray_spawn::ClsId;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSchedule, ObjectScheduleKind, ObjectSwitching};
use xrf_math::glam::Vec3;

/// Id of the test level, followed by that of another level.
pub(crate) static LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(0, "shore"));
pub(crate) static OTHER_LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(1, "hilltop"));

/// Returns the id of the first object in slot `index`.
pub(crate) fn id(index: u32) -> ObjectId {
  ObjectId::of_index(index)
}

/// Creates an object `x` metres along `+x` from the actor at the origin.
pub(crate) fn object(x: f32, switching: ObjectSwitching) -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker"),
    class: ClsId::AiStlS,
    position: Vec3::new(x, 0.0, 0.0),
    direction: Vec3::Z,
    game_vertex: Some(GraphVertexId::of_index(0)),
    placement: None,
    story_id: None,
    switching,
  }
}

/// Schedules object `index` as an A-Life group, which needs an update while offline.
pub(crate) fn schedule(registry: &mut ObjectRegistry, index: u32) {
  registry.set_schedule(
    id(index),
    ObjectSchedule {
      kind: ObjectScheduleKind::Group,
      direct_control: true,
      updated: None,
    },
  );
}

/// Creates a registry of `records` on the test level.
pub(crate) fn registry(records: Vec<ObjectRecord>) -> ObjectRegistry {
  let mut registry: ObjectRegistry = ObjectRegistry::default();

  for record in records {
    registry.create(record, Some(*LEVEL));
  }

  registry
}
