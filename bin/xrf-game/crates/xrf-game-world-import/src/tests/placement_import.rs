//! Placements read from a spawn's objects: their keys, story ids, holders, order and parts.

use uuid::Uuid;
use xray_spawn::{
  AlifeGraphPoint, AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectInherited, AlifeObjectShape,
  AlifeObjectSpaceRestrictor, ClsId, GameVertexId, GraphLevel as SpawnGraphLevel, Shape, SpawnId, SpawnPacketHeader,
  SpawnPlacedObject, SpawnPlacedObjects, SpawnSkippedObject,
};
use xrf_collections::HashMap;
use xrf_game_definition::DefinitionKey;
use xrf_game_graph::{GraphVertexId, WorldGraph, WorldGraphBuilder};
use xrf_game_objects::{ObjectSwitching, Placement, PlacementKey, Placements, StoryId};
use xrf_game_volumes::{VolumePart, VolumePartShape};
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Sphere, Vector3d};

use crate::placement_import::PlacementImport;
use crate::volume_import::VolumeImport;

/// Creates a graph whose level `shore` the file numbers 108, not 0.
fn graph() -> WorldGraph {
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  builder.add_level("shore", "level108");
  builder.build().expect("the test graph builds")
}

fn object(name: &str, custom_data: &str) -> AlifeObject {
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
      parent_id: SpawnPacketHeader::NO_PARENT_ID,
      phantom_id: u16::MAX,
      script_flags: 0,
      version: 128,
      game_type: 0,
      script_version: 0,
      client_data: Vec::new(),
      spawn_id: SpawnId::NONE,
    },
    clsid: ClsId::SpcRsS,
    inherited: AlifeObjectInherited::CseAlifeSpaceRestrictor(Box::new(AlifeObjectSpaceRestrictor {
      base: AlifeObjectAbstract {
        game_vertex_id: GameVertexId(0),
        distance: 0.0,
        direct_control: 0,
        level_vertex_id: 0,
        flags: 0,
        custom_data: String::from(custom_data),
        story_id: AlifeObjectAbstract::INVALID_STORY_ID,
        spawn_story_id: u32::MAX,
      },
      shape: Vec::new(),
      restrictor_type: 0,
    })),
  }
}

/// Creates the placed objects of a file from `objects`, each on level 108 and numbered by its place from 40.
fn placed(objects: Vec<AlifeObject>) -> SpawnPlacedObjects {
  SpawnPlacedObjects {
    levels: vec![SpawnGraphLevel {
      name: String::from("shore"),
      offset: Vector3d::ZERO,
      id: 108,
      section: String::from("level108"),
      guid: Uuid::nil(),
    }],
    total: objects.len() as u32 + 1,
    objects: (40..)
      .zip(objects)
      .map(|(id, mut object)| {
        object.header.spawn_id = SpawnId(id);

        SpawnPlacedObject {
          object,
          level: Some(108),
        }
      })
      .collect(),
    skipped: vec![SpawnSkippedObject {
      index: 7,
      reason: String::from("cut short"),
    }],
  }
}

fn import(placed: SpawnPlacedObjects) -> Placements {
  PlacementImport::create_placements(placed, &graph()).expect("the objects read")
}

#[test]
fn keys_placements_by_level_and_name_in_the_files_order() {
  let mut file: SpawnPlacedObjects = placed(vec![object("Zat Door.01", ""), object("actor", "")]);

  file.objects[1].level = None;

  let placements: Placements = import(file);
  let keys: Vec<&str> = placements.iter().map(|placement| placement.key.as_str()).collect();

  assert_eq!(keys, ["shore.zat_door_01", "actor"]);
  assert_eq!(
    placements.iter().map(|placement| placement.level).collect::<Vec<_>>(),
    [graph().find_level("shore").map(|level| level.id), None]
  );
}

#[test]
fn writes_keys_that_a_definition_file_can_name() {
  for name in ["zat_b7_actor-door", "Жарка 1", "a.b/c\\d", "[quoted] \"name\""] {
    let key: PlacementKey = PlacementKey::new(Some("L01 Escape"), name).expect("a key");

    for part in key.as_str().split('.') {
      assert_eq!(DefinitionKey::check_name(part), Ok(()), "{key}");
    }

    assert_eq!(key.as_str().split('.').count(), 2, "{key}");
  }
}

#[test]
fn takes_what_every_object_has_out_of_its_packet() {
  let mut file: SpawnPlacedObjects = placed(vec![object("Zat Door", "[logic]"), object("point", "")]);
  let [door, point] = file.objects.as_mut_slice() else {
    panic!("two objects");
  };

  door.object.header.position = Vector3d::new(1.0, 2.0, 3.0);
  door.object.header.direction = Vector3d::new(0.1, 0.2, 0.3);
  door
    .object
    .inherited
    .get_abstract_mut()
    .expect("a restrictor has one")
    .flags = u32::MAX;
  point.object.inherited = AlifeObjectInherited::CseAlifeGraphPoint(Box::new(AlifeGraphPoint {
    connection_point_name: String::new(),
    connection_level_name: String::new(),
    location0: 0,
    location1: 0,
    location2: 0,
    location3: 0,
  }));

  let placements: Placements = import(file);
  let [door, point]: [&Placement; 2] = placements
    .iter()
    .collect::<Vec<_>>()
    .try_into()
    .expect("two placements");

  assert_eq!(door.section, "space_restrictor");
  assert_eq!(door.name, "Zat Door", "the name as written, unlike the key");
  assert_eq!(door.class, ClsId::SpcRsS);
  assert_eq!(door.position, Vec3::new(1.0, 2.0, 3.0));
  assert_eq!(door.direction, Vec3::new(0.1, 0.2, 0.3));
  assert_eq!(door.game_vertex, Some(GraphVertexId::of_index(0)));
  assert_eq!(door.switching, ObjectSwitching::AlwaysOnline);
  assert_eq!(door.custom_data.as_deref(), Some("[logic]"));

  assert_eq!(point.game_vertex, None);
  assert_eq!(point.switching, ObjectSwitching::Never);
  assert_eq!(point.custom_data, None);
}

#[test]
fn gives_a_volume_to_a_restrictor_with_shapes_and_none_to_a_ladder() {
  let mut file: SpawnPlacedObjects = placed(vec![object("yard", ""), object("bare", ""), object("ladder", "")]);
  let shapes: Vec<Shape> = vec![
    Shape::Sphere(Sphere {
      center: Vector3d::new(1.0, 2.0, 3.0),
      radius: 5.0,
    }),
    Shape::Box(Affine3d {
      x_axis: Vector3d::new(4.0, 0.0, 0.0),
      y_axis: Vector3d::new(0.0, 5.0, 0.0),
      z_axis: Vector3d::new(0.0, 0.0, 6.0),
      translation: Vector3d::new(7.0, 8.0, 9.0),
    }),
  ];
  let base: AlifeObjectAbstract = file.objects[2]
    .object
    .inherited
    .get_abstract()
    .expect("a restrictor has one")
    .clone();

  file.objects[0]
    .object
    .inherited
    .get_shapes_mut()
    .expect("a restrictor has them")
    .clone_from(&shapes);
  file.objects[2].object.inherited = AlifeObjectInherited::CseAlifeObjectClimable(Box::new(AlifeObjectClimable {
    base: AlifeObjectShape { base, shape: shapes },
    game_material: String::new(),
  }));

  let volumes: HashMap<PlacementKey, VolumePart> = VolumeImport::create_parts(&import(file));

  assert_eq!(volumes.len(), 1);
  assert_eq!(
    volumes[&PlacementKey::new(Some("shore"), "yard").expect("a key")].shapes,
    [
      VolumePartShape::Sphere {
        center: Vec3::new(1.0, 2.0, 3.0),
        radius: 5.0,
      },
      VolumePartShape::Box {
        center: Vec3::new(7.0, 8.0, 9.0),
        sides: Mat3::from_diagonal(Vec3::new(4.0, 5.0, 6.0)),
      },
    ]
  );
}

#[test]
fn takes_story_ids_from_the_custom_data_that_names_one() {
  let placements: Placements = import(placed(vec![
    object(
      "door",
      "[logic]\nactive = nil\n[story_object]\nstory_id = zat_b7_door\n",
    ),
    object("unnamed", "[story_object]\n"),
    object("plain", "[logic]\nactive = nil\n"),
    object("broken", "[story_object\nstory_id = lost\n"),
  ]));
  let story_ids: Vec<Option<&str>> = placements
    .iter()
    .map(|placement| placement.story_id.as_ref().map(StoryId::as_str))
    .collect();

  assert_eq!(story_ids, [Some("zat_b7_door"), None, None, None]);
}

#[test]
fn names_holders_by_key_wherever_the_file_lists_them() {
  let mut file: SpawnPlacedObjects = placed(vec![object("knife", ""), object("box", ""), object("lost", "")]);

  file.objects[0].object.header.parent_id = 41;
  file.objects[2].object.header.parent_id = 900;

  let placements: Placements = import(file);
  let holders: Vec<Option<&str>> = placements
    .iter()
    .map(|placement: &Placement| placement.holder.as_ref().map(PlacementKey::as_str))
    .collect();

  assert_eq!(holders, [Some("shore.box"), None, None]);
}

#[test]
fn refuses_two_objects_of_one_key_and_an_object_on_no_known_level() {
  let error: String = PlacementImport::create_placements(placed(vec![object("a b", ""), object("a_b", "")]), &graph())
    .expect_err("refused")
    .to_string();

  assert!(error.contains("'a b' and 'a_b' share the key 'shore.a_b'"), "{error}");

  let mut stray: SpawnPlacedObjects = placed(vec![object("door", "")]);

  stray.objects[0].level = Some(9);

  let error: String = PlacementImport::create_placements(stray, &graph())
    .expect_err("refused")
    .to_string();

  assert!(error.contains("'door' stands on level 9"), "{error}");
}
