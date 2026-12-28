use xray_spawn::{ClsId, SpawnId};
use xrf_game_graph::GraphVertexId;
use xrf_game_serialization::{StateHasher, StateSerialize};
use xrf_math::glam::Vec3;

use crate::record::object_record::ObjectRecord;
use crate::record::object_switching::ObjectSwitching;

/// Creates a stalker record at the origin on game vertex 1 and level vertex 2.
pub(crate) fn record() -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker_0001"),
    class: ClsId::AiStlS,
    position: Vec3::ZERO,
    direction: Vec3::Z,
    game_vertex: Some(GraphVertexId::of_index(1)),
    level_vertex: Some(2),
    story_id: None,
    spawn_id: SpawnId(0),
    switching: ObjectSwitching::ByDistance,
  }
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
pub(crate) fn assert_each_change_digests_apart<T: StateSerialize + Clone>(base: &T, changes: &[DigestChange<T>]) {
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
