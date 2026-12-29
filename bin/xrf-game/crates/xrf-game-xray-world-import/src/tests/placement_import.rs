//! Placements read from a spawn's objects: their keys, story ids, holders and parts.

use uuid::Uuid;
use xray_spawn::{
  AlifeGraphPoint, AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectDynamic, AlifeObjectDynamicVisual,
  AlifeObjectHangingLamp, AlifeObjectInherited, AlifeObjectItem, AlifeObjectItemWeapon, AlifeObjectShape,
  AlifeObjectSkeleton, AlifeObjectSmartCover, AlifeObjectSpaceRestrictor, AlifeObjectTraderAbstract, AlifeSmartCover,
  AlifeSmartTerrain, AlifeSmartZone, ClsId, GameVertexId, GraphLevel as SpawnGraphLevel, Shape, SpawnId,
  SpawnPacketHeader, SpawnPlacedObject, SpawnPlacedObjects, SpawnSkippedObject,
};
use xrf_collections::HashMap;
use xrf_game_definition::DefinitionKey;
use xrf_game_graph::{GraphVertexId, WorldGraph, WorldGraphBuilder};
use xrf_game_inventory::ItemPart;
use xrf_game_movement::LadderPart;
use xrf_game_objects::{
  ObjectSwitching, ObjectTrader, ObjectVisual, ObjectWeapon, Placement, PlacementKey, Placements, StoryId,
};
use xrf_game_state::PlacementParts;
use xrf_game_volumes::{VolumePart, VolumePartShape};
use xrf_math::glam::{Mat3, Vec3};
use xrf_math::{Affine3d, Sphere, Vector3d};

use crate::part_import::PartImport;
use crate::placement_import::PlacementImport;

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
  PlacementImport::create_placements(placed, &graph())
    .expect("the objects read")
    .0
}

/// Creates the packet of a hanging lamp with `light_flags` over `base`.
fn lamp(base: &AlifeObjectAbstract, light_flags: u16) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeObjectHangingLamp(Box::new(AlifeObjectHangingLamp {
    base: AlifeObjectDynamicVisual {
      base: base.clone(),
      visual_name: String::from("lamp"),
      visual_flags: 0,
    },
    skeleton: AlifeObjectSkeleton {
      name: String::new(),
      flags: 0,
      source_id: u16::MAX,
    },
    main_color: 0,
    main_brightness: 0.0,
    color_animator: String::new(),
    main_range: 0.0,
    light_flags,
    startup_animation: String::new(),
    fixed_bones: String::new(),
    health: 1.0,
    virtual_size: 0.0,
    ambient_radius: 0.0,
    ambient_power: 0.0,
    ambient_texture: String::new(),
    light_texture: String::new(),
    light_bone: String::new(),
    spot_cone_angle: 0.0,
    glow_texture: String::new(),
    glow_radius: 0.0,
    light_ambient_bone: String::new(),
    volumetric_quality: 0.0,
    volumetric_intensity: 0.0,
    volumetric_distance: 0.0,
  }))
}

#[test]
fn keys_placements_by_level_and_name() {
  let mut file: SpawnPlacedObjects = placed(vec![object("Zat Door.01", ""), object("actor", "")]);

  file.objects[1].level = None;

  let placements: Placements = import(file);
  let keys: Vec<&str> = placements.iter().map(|placement| placement.key.as_str()).collect();

  assert_eq!(keys, ["actor", "shore.zat_door_01"]);
  assert_eq!(
    placements.iter().map(|placement| placement.level).collect::<Vec<_>>(),
    [None, graph().find_level("shore").map(|level| level.id)]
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
  let [point, door]: [&Placement; 2] = placements
    .iter()
    .collect::<Vec<_>>()
    .try_into()
    .expect("two placements");

  assert_eq!(door.entity.as_str(), "space_restrictor");
  assert_eq!(door.name, "Zat Door", "the name as written, unlike the key");
  assert_eq!(door.position, Vec3::new(1.0, 2.0, 3.0));
  assert_eq!(door.direction, Vec3::new(0.1, 0.2, 0.3));
  assert_eq!(door.game_vertex, Some(GraphVertexId::of_index(0)));
  assert_eq!(
    door.switching, None,
    "free to go online and offline, so its entity decides"
  );
  assert_eq!(door.custom_data.as_deref(), Some("[logic]"));

  assert_eq!(point.game_vertex, None);
  assert_eq!(point.switching, Some(ObjectSwitching::Never));
  assert_eq!(point.custom_data, None);
}

#[test]
fn holds_an_object_to_the_switching_of_its_flags_unless_a_smart_cover() {
  const ONLINE: u32 = 1 << 1;
  const OFFLINE: u32 = 1 << 2;

  let names: [&str; 4] = ["free", "kept_online", "kept_offline", "cover"];
  let mut file: SpawnPlacedObjects = placed(names.map(|name| object(name, "")).into());

  for (placed, flags) in file.objects.iter_mut().zip([ONLINE | OFFLINE, ONLINE, OFFLINE, 0]) {
    let base: &mut AlifeObjectAbstract = placed
      .object
      .inherited
      .get_abstract_mut()
      .expect("a restrictor has one");

    base.flags = flags;

    if placed.object.header.name == "cover" {
      placed.object.inherited = AlifeObjectInherited::SeSmartCover(Box::new(AlifeSmartCover {
        base: AlifeObjectSmartCover {
          base: AlifeObjectDynamic { base: base.clone() },
          shape: Vec::new(),
          description: String::new(),
          hold_position_time: 0.0,
          enter_min_enemy_distance: 0.0,
          exit_min_enemy_distance: 0.0,
          is_combat_cover: 0,
          can_fire: 0,
        },
        last_description: String::new(),
        loopholes: Vec::new(),
      }));
    }
  }

  assert_eq!(
    import(file)
      .iter()
      .map(|placement| placement.switching)
      .collect::<Vec<Option<ObjectSwitching>>>(),
    [
      None,
      None,
      Some(ObjectSwitching::AlwaysOffline),
      Some(ObjectSwitching::AlwaysOnline)
    ],
    "of the cover, the free, the kept offline and the kept online"
  );
}

#[test]
fn gives_each_class_its_parts_and_no_volume_to_a_ladder() {
  let mut file: SpawnPlacedObjects = placed(vec![
    object("yard", ""),
    object("bare", ""),
    object("ladder", ""),
    object("pole", ""),
    object("smart", "[smart_terrain]"),
    object("lamp", ""),
    object("dark_lamp", ""),
  ]);
  let base: AlifeObjectAbstract = file.objects[2]
    .object
    .inherited
    .get_abstract()
    .expect("a restrictor has one")
    .clone();
  let ball: Shape = Shape::Sphere(Sphere {
    center: Vector3d::new(1.0, 2.0, 3.0),
    radius: 5.0,
  });
  let cuboid: Shape = Shape::Box(Affine3d {
    x_axis: Vector3d::new(4.0, 0.0, 0.0),
    y_axis: Vector3d::new(0.0, 5.0, 0.0),
    z_axis: Vector3d::new(0.0, 0.0, 6.0),
    translation: Vector3d::new(7.0, 8.0, 9.0),
  });
  let climable = |shape: Shape| {
    AlifeObjectInherited::CseAlifeObjectClimable(Box::new(AlifeObjectClimable {
      base: AlifeObjectShape {
        base: base.clone(),
        shape: vec![shape],
      },
      game_material: String::new(),
    }))
  };

  file.objects[0]
    .object
    .inherited
    .get_shapes_mut()
    .expect("a restrictor has them")
    .extend([ball.clone(), cuboid.clone()]);
  file.objects[2].object.inherited = climable(cuboid);
  file.objects[3].object.inherited = climable(ball);
  file.objects[4].object.inherited = AlifeObjectInherited::SeSmartTerrain(Box::new(AlifeSmartTerrain {
    base: AlifeSmartZone {
      base: AlifeObjectSpaceRestrictor {
        base: base.clone(),
        shape: Vec::new(),
        restrictor_type: 0,
      },
    },
    arriving_objects_count: 0,
    object_job_descriptors_count: 0,
    dead_objects_infos_count: 0,
    smart_terrain_actor_control: 0,
    respawn_point: 0,
    staying_objects_count: 0,
  }));
  file.objects[5].object.inherited = lamp(&base, AlifeObjectHangingLamp::FLAG_R2);
  file.objects[6].object.inherited = lamp(&base, 0);

  let key = |name: &str| PlacementKey::new(Some("shore"), name).expect("a key");
  let visual: ObjectVisual = ObjectVisual::of_name("lamp").expect("a model");
  let (_, parts): (Placements, PlacementParts) = PlacementImport::create_placements(file, &graph()).expect("reads");

  assert_eq!(
    parts,
    PlacementParts {
      volumes: HashMap::from_iter([(
        key("yard"),
        VolumePart {
          shapes: vec![
            VolumePartShape::Sphere {
              center: Vec3::new(1.0, 2.0, 3.0),
              radius: 5.0,
            },
            VolumePartShape::Box {
              center: Vec3::new(7.0, 8.0, 9.0),
              sides: Mat3::from_diagonal(Vec3::new(4.0, 5.0, 6.0)),
            },
          ],
        },
      )]),
      ladders: HashMap::from_iter([(
        key("ladder"),
        LadderPart {
          half_size: Vec3::new(4.0, 5.0, 6.0),
        },
      )]),
      visuals: HashMap::from_iter([(key("lamp"), visual)]),
      ..PlacementParts::default()
    }
  );
}

#[test]
fn tells_only_how_an_item_differs_from_a_new_one_a_weapon_by_its_update_packet() {
  let mut file: SpawnPlacedObjects = placed(vec![
    object("rifle", ""),
    object("medal", ""),
    object("door", ""),
    object("new_rifle", ""),
  ]);
  let base: AlifeObjectAbstract = file.objects[0]
    .object
    .inherited
    .get_abstract()
    .expect("a restrictor has one")
    .clone();

  let item = |visual: &str, condition: f32| AlifeObjectItem {
    base: AlifeObjectDynamicVisual {
      base: base.clone(),
      visual_name: String::from(visual),
      visual_flags: 0,
    },
    condition,
    upgrades: Vec::new(),
    update_state: None,
  };

  let weapon = |update_condition: u8, rounds: u16, ammo_type: u8, addons: u8| AlifeObjectItemWeapon {
    base: item("weapons\\ak74.ogf", 0.5),
    ammo_current: 90,
    ammo_elapsed: 3,
    weapon_state: 0,
    addon_flags: 0,
    ammo_type: 0,
    elapsed_grenades: 0,
    update_condition,
    update_weapon_flags: 0,
    update_ammo_elapsed: rounds,
    update_addon_flags: addons,
    update_ammo_type: ammo_type,
    update_weapon_state: 0,
    update_zoom: 0,
  };

  file.objects[0].object.inherited = AlifeObjectInherited::CseAlifeItemWeapon(Box::new(weapon(0, 30, 1, 2)));
  file.objects[1].object.inherited = AlifeObjectInherited::CseAlifeItem(Box::new(item("medal", 1.0)));
  // A full weapon's byte unpacks just under 1.
  file.objects[3].object.inherited = AlifeObjectInherited::CseAlifeItemWeapon(Box::new(weapon(u8::MAX, 0, 0, 0)));

  let key = |name: &str| PlacementKey::new(Some("shore"), name).expect("a key");
  let visual = |name: &str| ObjectVisual::of_name(name).expect("a model");
  let (_, parts): (Placements, PlacementParts) = PlacementImport::create_placements(file, &graph()).expect("reads");

  assert_eq!(
    parts,
    PlacementParts {
      visuals: HashMap::from_iter([
        (key("rifle"), visual("weapons\\ak74")),
        (key("medal"), visual("medal")),
        (key("new_rifle"), visual("weapons\\ak74")),
      ]),
      items: HashMap::from_iter([(
        key("rifle"),
        ItemPart {
          condition: Some(0.0),
          box_rounds: None,
          weapon: Some(ObjectWeapon {
            rounds: 30,
            ammo_type: 1,
            addon_flags: 2,
          }),
        },
      )]),
      ..PlacementParts::default()
    }
  );
}

#[test]
fn starts_a_trader_without_the_values_its_packet_leaves_unset() {
  assert_eq!(
    PartImport::read_trader(&AlifeObjectTraderAbstract {
      money: 0,
      specific_character: String::new(),
      trader_flags: 3,
      character_profile: String::from("sim_default_stalker_0"),
      community_index: u32::MAX,
      rank: 0x8000_0001,
      reputation: (-20_i32).cast_unsigned(),
      character_name: String::new(),
      dead_body_can_take: 1,
      dead_body_closed: 0,
    }),
    ObjectTrader {
      profile: String::from("sim_default_stalker_0"),
      character: None,
      rank: None,
      reputation: Some(-20),
      is_infinite_ammo: true,
    }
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

  assert_eq!(
    story_ids,
    [None, Some("zat_b7_door"), None, None],
    "of the broken, the door, the plain and the unnamed"
  );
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

  assert_eq!(
    holders,
    [None, Some("shore.box"), None],
    "of the box, the knife and the lost"
  );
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
