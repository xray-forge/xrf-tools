use std::sync::LazyLock;

use xray_spawn::ClsId;
use xrf_game_graph::{GraphVertex, GraphVertexId, LevelId, WorldGraph, WorldGraphBuilder};
use xrf_game_serialization::{StateHasher, StateSerialize};
use xrf_math::glam::Vec3;

use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::record::object_record::ObjectRecord;
use crate::record::object_rows::ObjectRows;
use crate::record::object_switching::ObjectSwitching;

/// Level most test objects stand on.
pub(crate) static LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(0, "zaton"));

/// Another level.
pub(crate) static OTHER_LEVEL: LazyLock<LevelId> = LazyLock::new(|| LevelId::new(1, "jupiter"));

/// Creates a graph of the two levels, with vertices at 0 and 100 m along x on the first.
pub(crate) fn graph() -> WorldGraph {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();
  let level: LevelId = builder.add_level("zaton", "level108");

  builder.add_level("jupiter", "level115");

  for x in [0.0, 100.0] {
    builder.add_vertex(GraphVertex {
      level,
      level_point: Vec3::new(x, 0.0, 0.0),
      game_point: Vec3::new(x, 0.0, 0.0),
      kind: [0; 4],
    });
  }

  builder.build().expect("the test graph builds")
}

/// Creates a stalker record at the origin on game vertex 1.
pub(crate) fn record() -> ObjectRecord {
  ObjectRecord {
    section: String::from("stalker"),
    name: String::from("stalker_0001"),
    class: ClsId::AiStlS,
    position: Vec3::ZERO,
    direction: Vec3::Z,
    game_vertex: Some(GraphVertexId::of_index(1)),
    placement: None,
    story_id: None,
    switching: ObjectSwitching::ByDistance,
  }
}

/// Creates the placement of a restrictor, `name`, on the first level.
pub(crate) fn placement(name: &str) -> Placement {
  Placement {
    key: PlacementKey::new(Some("zaton"), name).expect("a name"),
    level: Some(*LEVEL),
    story_id: None,
    holder: None,
    section: String::from("space_restrictor"),
    name: String::from(name),
    class: ClsId::SpcRsS,
    position: Vec3::new(1.0, 2.0, 3.0),
    direction: Vec3::ZERO,
    game_vertex: Some(GraphVertexId::of_index(0)),
    switching: ObjectSwitching::AlwaysOnline,
    custom_data: None,
    rows: ObjectRows::default(),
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
