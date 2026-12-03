use xrf_game_hooks::HookRegistry;
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, StateDigest, StateHasher};
use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::hooks::movement_hooks::MovementHooks;

/// Creates a hook registry holding movement's defaults.
pub(crate) fn hooks() -> HookRegistry {
  MovementHooks::of_defaults().expect("movement's points")
}

/// Returns the player id in `objects()`.
pub(crate) fn player_id() -> ObjectId {
  ObjectId::of_index(0)
}

/// Creates a registry with a new game's player record at the origin, at `player_id()`.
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

/// Named value change for digest tests.
pub(crate) struct DigestChange<T> {
  name: &'static str,
  change: fn(&mut T),
}

impl<T> DigestChange<T> {
  pub(crate) fn new(name: &'static str, change: fn(&mut T)) -> Self {
    Self { name, change }
  }
}

/// Asserts that each change of `base` changes its digest.
pub(crate) fn assert_each_change_digests_apart<T: StateDigest + Clone>(base: &T, changes: &[DigestChange<T>]) {
  let digest: u64 = StateHasher::hash_of(base);

  for DigestChange { name, change } in changes {
    let mut changed: T = base.clone();

    change(&mut changed);

    assert_ne!(
      StateHasher::hash_of(&changed),
      digest,
      "a change of {name} moves no digest"
    );
  }
}

/// Returns the player position in `objects`.
pub(crate) fn player_position(objects: &ObjectRegistry) -> Vec3 {
  objects.get_place(player_id()).expect("the player's place").position
}
