use std::sync::LazyLock;

use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectInherited, AlifeObjectSpaceRestrictor, ClsId, GameVertexId, SpawnId,
  SpawnPacketHeader,
};
use xrf_game_graph::{GraphVertex, GraphVertexId, LevelId, WorldGraph, WorldGraphBuilder};
use xrf_game_serialization::{StateHasher, StateSerialize};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::placement::placement::Placement;
use crate::placement::placement_key::PlacementKey;
use crate::record::object_record::ObjectRecord;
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

/// Creates an object of the spawn, `name`, of a class with nothing of its own.
pub(crate) fn spawned(name: &str) -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("space_restrictor"),
      name: String::from(name),
      script_game_id: 0,
      script_rp: 0,
      position: Vector3d::new(1.0, 2.0, 3.0),
      direction: Vector3d::ZERO,
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 0,
      version: 128,
      game_type: 0,
      script_version: 0,
      client_data: Vec::new(),
      spawn_id: SpawnId(0),
    },
    clsid: ClsId::SpcRsS,
    inherited: AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(0),
        distance: 0.0,
        direct_control: 0,
        level_vertex_id: 0,
        flags: 0,
        custom_data: String::new(),
        story_id: AlifeObjectAbstract::INVALID_STORY_ID,
        spawn_story_id: u32::MAX,
      },
      shape: Vec::new(),
      restrictor_type: 0,
    })),
  }
}

/// Creates the placement of [`spawned`] `name` on the first level.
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
    object: spawned(name),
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
