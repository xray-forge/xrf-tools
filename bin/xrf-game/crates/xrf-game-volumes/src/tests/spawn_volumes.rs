//! Volumes read from the spawn: which objects have one, on which level and where.

use xray_spawn::{
  AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectShape,
  AlifeObjectSpaceRestrictor, ClsId, GameVertexId, Shape, SpawnId, SpawnPacketHeader, SpawnPlacedObject,
  SpawnPlacedObjects,
};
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

/// Creates an object `name` at 100 m along x.
fn create_object(name: &str, class: ClsId, inherited: AlifeObjectInherited) -> AlifeObject {
  AlifeObject {
    header: SpawnPacketHeader {
      id: u16::MAX,
      net_action: 1,
      section: String::from("space_restrictor"),
      name: String::from(name),
      script_game_id: 0,
      script_rp: 0,
      position: Vector3d::new(100.0, 0.0, 0.0),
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
  let place = |object: AlifeObject, level: Option<u8>| SpawnPlacedObject { object, level };
  let objects: Vec<SpawnPlacedObject> = vec![
    place(create_restrictor("Zat_Yard", vec![flat.clone(), ball.clone()]), Some(1)),
    place(create_restrictor("zat_flat", vec![flat]), Some(1)),
    place(create_restrictor("zat_nowhere", vec![ball]), None),
    place(ladder, Some(1)),
  ];
  let volumes: SpawnVolumes = SpawnVolumes::of_spawn(&SpawnPlacedObjects {
    levels: Vec::new(),
    total: 4,
    objects,
    skipped: Vec::new(),
  });

  assert_eq!(volumes.get_names().iter().collect::<Vec<&String>>(), ["zat_yard"]);
  assert_eq!(volumes.get(Some(1)).get_volumes().len(), 1);
  assert_eq!(volumes.get(Some(1)).list_at(Vec3::new(104.0, 0.0, 0.0)).count(), 1);
  assert_eq!(volumes.get(Some(1)).list_at(Vec3::ZERO).count(), 0);
  assert!(volumes.get(Some(2)).get_volumes().is_empty());
  assert!(volumes.get(None).get_volumes().is_empty());
}
