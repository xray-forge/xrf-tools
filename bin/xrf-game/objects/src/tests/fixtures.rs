use xrf_math::glam::Vec3;
use xrf_spawn::ClsId;

use crate::digest::state_digest::StateDigest;
use crate::digest::state_hasher::StateHasher;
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

/// One change of a value a digest test makes, named for the field it changes.
pub(crate) struct DigestChange<T> {
  name: &'static str,
  change: fn(&mut T),
}

impl<T> DigestChange<T> {
  pub(crate) fn new(name: &'static str, change: fn(&mut T)) -> Self {
    Self { name, change }
  }
}

/// Asserts that each change of `base` digests apart from it.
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
