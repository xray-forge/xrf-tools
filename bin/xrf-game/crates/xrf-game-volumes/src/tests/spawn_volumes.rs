//! Volumes read from the spawn: which objects have one, on which level and where.

use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectShape,
  AlifeObjectSpaceRestrictor, ClsId, GameVertexId, Shape, SpawnId, SpawnPacketHeader,
};
use xrf_game_graph::LevelId;
use xrf_game_objects::{ObjectSwitching, Placement, PlacementKey, Placements};
use xrf_math::glam::Vec3;
use xrf_math::{Affine3d, Sphere, Vector3d};

use crate::level::spawn_volumes::SpawnVolumes;

fn create_base() -> AlifeObjectAbstract {
  AlifeObjectAbstract {
    game_vertex_id: GameVertexId(0),
    distance: 0.0,
    direct_control: 0,
    level_vertex_id: 0,
    flags: 0,
    custom_data: String::new(),
    story_id: AlifeObjectAbstract::INVALID_STORY_ID,
    spawn_story_id: u32::MAX,
  }
}

/// Creates the packet of an object `name`.
fn create_object(name: &str, class: ClsId, inherited: AlifeObjectInherited) -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("space_restrictor"),
      name: String::from(name),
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
    clsid: class,
    inherited,
  }
}

fn create_restrictor(name: &str, shape: Vec<Shape>) -> AlifeObject {
  create_object(
    name,
    ClsId::SpcRsS,
    AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
      base: create_base(),
      shape,
      restrictor_type: 0,
    })),
  )
}

#[test]
fn reads_the_zones_of_each_level_and_leaves_out_ladders_and_flat_boxes() {
  let ball: Shape = Shape::Sphere(Sphere {
    center: Vector3d::ZERO,
    radius: 5.0,
  });
  let flat: Shape = Shape::Box(Affine3d {
    x_axis: Vector3d::X,
    y_axis: Vector3d::ZERO,
    z_axis: Vector3d::Z,
    translation: Vector3d::ZERO,
  });
  let ladder: AlifeObject = create_object(
    "ladder",
    ClsId::OClmbl,
    AlifeObjectInherited::CseAlifeObjectClimable(Box::new(AlifeObjectClimable {
      base: AlifeObjectShape {
        base: create_base(),
        shape: vec![ball.clone()],
      },
      game_material: String::new(),
    })),
  );
  let shore: LevelId = LevelId::new(0, "shore");
  let mut placements: Placements = Placements::default();

  for (object, level) in [
    (
      create_restrictor("Zat_Yard", vec![flat.clone(), ball.clone()]),
      Some(shore),
    ),
    (create_restrictor("zat_flat", vec![flat]), Some(shore)),
    (create_restrictor("zat_nowhere", vec![ball]), None),
    (ladder, Some(shore)),
  ] {
    placements
      .add(Placement {
        key: PlacementKey::new(None, &object.header.name).expect("a key"),
        level,
        story_id: None,
        holder: None,
        section: object.header.section.clone(),
        name: object.header.name.clone(),
        class: object.clsid.clone(),
        position: Vec3::new(100.0, 0.0, 0.0),
        direction: Vec3::ZERO,
        game_vertex: None,
        switching: ObjectSwitching::AlwaysOnline,
        custom_data: None,
        object,
      })
      .expect("a key of its own");
  }

  let volumes: SpawnVolumes = SpawnVolumes::of_placements(&placements);

  assert_eq!(volumes.get_names().iter().collect::<Vec<&String>>(), ["zat_yard"]);
  assert_eq!(volumes.get(Some(shore)).get_volumes().len(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::new(104.0, 0.0, 0.0)).count(), 1);
  assert_eq!(volumes.get(Some(shore)).list_at(Vec3::ZERO).count(), 0);
  assert!(volumes.get(Some(LevelId::new(1, "hilltop"))).get_volumes().is_empty());
  assert!(volumes.get(None).get_volumes().is_empty());
}
