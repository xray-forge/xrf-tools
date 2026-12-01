use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

/// The player's id in `objects()`.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(0)
}

/// A registry holding the player's record as a new game holds it, at the origin, at `player_id()`.
pub(crate) fn objects() -> ObjectRegistry {
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let player: Option<ObjectId> = objects.create(
    ObjectRecord {
      section: String::from("actor"),
      name: String::from("actor"),
      class: ClsId::SActor,
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      game_vertex: None,
      level_vertex: None,
      story_id: None,
      spawn_id: 0,
      switching: ObjectSwitching::ByDistance,
    },
    None,
  );

  assert_eq!(player, Some(player_id()));

  objects
}

/// Where the player stands in `objects`.
pub(crate) fn player_position(objects: &ObjectRegistry) -> Vec3 {
  objects.get_place(player_id()).expect("the player's place").position
}
