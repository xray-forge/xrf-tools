//! Volumes placed from the spawn: which objects have one, on which level and where.

use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectInherited, AlifeObjectSpaceRestrictor, ClsId, GameVertexId, SpawnId,
  SpawnPacketHeader,
};
use xrf_collections::HashMap;
use xrf_game_graph::LevelId;
use xrf_game_objects::{ObjectSwitching, Placement, PlacementKey, Placements};
use xrf_math::Vector3d;
use xrf_math::glam::{Mat3, Vec3};

use crate::level::spawn_volumes::SpawnVolumes;
use crate::part::volume_part::VolumePart;
use crate::part::volume_part_shape::VolumePartShape;

/// Creates a packet that no test reads, which a placement still carries.
fn create_packet() -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::new(),
      name: String::new(),
      script_game_id: 0,
      script_rp: 0,
      position: Vector3d::ZERO,
      direction: Vector3d::ZERO,
      respawn_time: 0,
      parent_id: u16::MAX,
      phantom_id: u16::MAX,
      script_flags: 0,
      version: 128,
      game_type: 0,
      script_version: 0,
      client_data: Vec::new(),
      spawn_id: SpawnId(1),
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

/// Creates the placement `name` at 100 m along x of `level`.
fn create_placement(name: &str, level: Option<LevelId>) -> Placement {
  Placement {
    key: PlacementKey::new(None, name).expect("a key"),
    level,
    story_id: None,
    holder: None,
    section: String::from("space_restrictor"),
    name: String::from(name),
    class: ClsId::SpcRsS,
    position: Vec3::new(100.0, 0.0, 0.0),
    direction: Vec3::ZERO,
    game_vertex: None,
    switching: ObjectSwitching::AlwaysOnline,
    custom_data: None,
    object: create_packet(),
  }
}

#[test]
fn places_the_volumes_of_each_level_and_leaves_out_flat_boxes_and_objects_without_one() {
  let ball: VolumePartShape = VolumePartShape::Sphere {
    center: Vec3::ZERO,
    radius: 5.0,
  };
  let flat: VolumePartShape = VolumePartShape::Box {
    center: Vec3::ZERO,
    sides: Mat3::from_diagonal(Vec3::new(1.0, 0.0, 1.0)),
  };
  let shore: LevelId = LevelId::new(0, "shore");
  let mut placements: Placements = Placements::default();
  let mut parts: HashMap<PlacementKey, VolumePart> = HashMap::default();

  for (name, level, shapes) in [
    ("Zat_Yard", Some(shore), vec![flat, ball]),
    ("zat_flat", Some(shore), vec![flat]),
    ("zat_nowhere", None, vec![ball]),
    ("zat_door", Some(shore), Vec::new()),
  ] {
    let placement: Placement = create_placement(name, level);

    if !shapes.is_empty() {
      parts.insert(placement.key.clone(), VolumePart { shapes });
    }

    placements.add(placement).expect("a key of its own");
  }

  let volumes: SpawnVolumes = SpawnVolumes::of_placements(&placements, &parts);

  assert_eq!(volumes.get_names().iter().collect::<Vec<&String>>(), ["zat_yard"]);
  assert_eq!(volumes.get(Some(shore)).get_volumes().len(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::new(104.0, 0.0, 0.0)).count(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::ZERO).count(), 0);
  assert!(volumes.get(Some(LevelId::new(1, "hilltop"))).get_volumes().is_empty());
  assert!(volumes.get(None).get_volumes().is_empty());
}
