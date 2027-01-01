//! Placements written from a spawn's objects: only what their entity does not say, and notes of what is left out.

use uuid::Uuid;
use xray_spawn::{
  AlifeGraphPoint, AlifeObject, AlifeObjectAbstract, AlifeObjectClimable, AlifeObjectCreature, AlifeObjectDynamic,
  AlifeObjectDynamicVisual, AlifeObjectHangingLamp, AlifeObjectInherited, AlifeObjectItem, AlifeObjectItemAmmo,
  AlifeObjectItemWeapon, AlifeObjectShape, AlifeObjectSkeleton, AlifeObjectSmartCover, AlifeObjectSpaceRestrictor,
  AlifeObjectTraderAbstract, AlifeSmartCover, ClsId, GameVertexId, GraphLevel, Shape, SpawnId, SpawnPacketHeader,
  SpawnPlacedObject, SpawnPlacedObjects, SpawnSkippedObject,
};
use xrf_collections::HashMap;
use xrf_game_config::ConfigFile;
use xrf_game_definition::{DefinitionWriter, WrittenDefinition};
use xrf_game_state::PlacementDefinition;
use xrf_level_source::LevelSpawnRelease;
use xrf_ltx::Section;
use xrf_math::{Affine3d, Sphere, Vector3d};

use crate::entity::entity_section::EntitySection;
use crate::entity::entity_sections::EntitySections;
use crate::import::config_reader::ConfigReader;
use crate::import::definition_import_note::DefinitionImportNote;
use crate::import::object_sections::ObjectSections;
use crate::import::xray_config_files::XrayConfigFiles;
use crate::import::xray_definition_import::XrayDefinitionImport;
use crate::import::xray_spawn::XraySpawn;
use crate::placement::placed_item_import::PlacedItemImport;
use crate::placement::placement_import::PlacementImport;
use crate::relation::relation_import::RelationImport;
use crate::tests::fixtures::create_spawn;
use crate::weapon::weapon_mount_import::WeaponMountImport;

const SYSTEM: &str = "\
[space_restrictor]
class = SPC_RS_S

[smart_terrain]
class = SMRTTRRN

[smart_cover]
class = SMRT_C_S

[climable_object]
class = O_CLMBL

[camp_zone]
class = SPC_RS_S
custom_data = scripts\\camp.ltx

[quest_zone]
class = SPC_RS_S
story_id = quest

[lights_hanging_lamp]
class = SO_HLAMP

[crow]
class = AI_CROW
visual = crow

[medal]
class = II_ATTCH
visual = medal

[inventory_box]
class = O_INVBOX

[ammo_pm]
class = AMMO_S
visual = ammo_pm
box_size = 20
";

/// Creates the restrictor `name` with `custom_data`, free to go online and offline.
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
        flags: u32::MAX,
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
    levels: vec![GraphLevel {
      name: String::from("Shore"),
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

/// Creates the packet of a hanging lamp with `light_flags` over `base`, orange and as wide as a quarter turn.
fn lamp(base: &AlifeObjectAbstract, light_flags: u16) -> AlifeObjectHangingLamp {
  AlifeObjectHangingLamp {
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
    main_color: 0xFFFF_3300,
    main_brightness: 0.5,
    color_animator: String::from("light\\idle"),
    main_range: 6.0,
    light_flags,
    startup_animation: String::new(),
    fixed_bones: String::new(),
    health: 1.0,
    virtual_size: 0.1,
    ambient_radius: 2.0,
    ambient_power: 0.25,
    ambient_texture: String::new(),
    light_texture: String::from("lights\\spot"),
    light_bone: String::from("bone_lamp"),
    spot_cone_angle: std::f32::consts::FRAC_PI_2,
    glow_texture: String::new(),
    glow_radius: 0.0,
    light_ambient_bone: String::from("bone_omni"),
    volumetric_quality: 1.0,
    volumetric_intensity: 0.5,
    volumetric_distance: 1.0,
  }
}

/// Creates the lamp `name` of the packet `lamp`.
fn lamp_object(name: &str, lamp: AlifeObjectHangingLamp) -> AlifeObject {
  object_of(
    name,
    "lights_hanging_lamp",
    AlifeObjectInherited::CseAlifeObjectHangingLamp(Box::new(lamp)),
  )
}

/// Imports `placed` with the sections of [`SYSTEM`], and returns the text of its placements by name, those of the whole
/// world and of its level together, and the notes about objects.
fn import(placed: SpawnPlacedObjects) -> (String, Vec<String>) {
  let (world, notes) = import_world(placed.clone());
  let (level, _) = import_level(placed);
  let mut placements: Vec<&str> = world
    .split("\n\n")
    .chain(level.split("\n\n"))
    .map(str::trim_end)
    .filter(|text| !text.is_empty())
    .collect();

  placements.sort_unstable();

  (
    placements
      .iter()
      .map(|text| format!("{text}\n"))
      .collect::<Vec<String>>()
      .join("\n"),
    notes,
  )
}

/// Imports `placed` as [`import`] does, and returns the text of what is placed for the whole world alone.
fn import_world(placed: SpawnPlacedObjects) -> (String, Vec<String>) {
  import_file(&create_spawn(placed, Vec::new()), "placements/shore.ltx")
}

/// Imports `placed` as [`import`] does, and returns the text of what is read with the level alone.
fn import_level(placed: SpawnPlacedObjects) -> (String, Vec<String>) {
  import_file(&create_spawn(placed, Vec::new()), "levels/shore/placements.ltx")
}

/// Imports `spawn` as [`import`] does, and returns the text of the file `path`.
fn import_file(spawn: &XraySpawn, path: &str) -> (String, Vec<String>) {
  let config: ConfigFile = ConfigFile::parse("system.ltx", SYSTEM).expect("the config reads");
  let import: XrayDefinitionImport =
    XrayDefinitionImport::read(&config, &XrayConfigFiles::default(), Some(spawn)).expect("imported");
  let notes: Vec<String> = import
    .notes
    .iter()
    .filter(|note| !config.has_section(&note.section) && note.section != "spawn object 7")
    .map(ToString::to_string)
    .collect();

  assert_eq!(import.issues.count_failures(), 0, "{:?}", import.issues);

  (
    import
      .files
      .into_iter()
      .find(|file| file.path == path)
      .map_or_else(String::new, |file| file.text.replace("\r\n", "\n")),
    notes,
  )
}

fn get_base() -> AlifeObjectAbstract {
  object("base", "")
    .inherited
    .get_abstract()
    .expect("a restrictor has one")
    .clone()
}

/// Creates the object `name` of `section`, with the packet `inherited`.
fn object_of(name: &str, section: &str, inherited: AlifeObjectInherited) -> AlifeObject {
  let mut object: AlifeObject = object(name, "");

  object.header.section = String::from(section);
  object.inherited = inherited;

  object
}

fn visual(name: &str) -> AlifeObjectDynamicVisual {
  AlifeObjectDynamicVisual {
    base: get_base(),
    visual_name: String::from(name),
    visual_flags: 0,
  }
}

fn item(name: &str, condition: f32) -> AlifeObjectItem {
  AlifeObjectItem {
    base: visual(name),
    condition,
    upgrades: Vec::new(),
    update_state: None,
  }
}

/// Returns the text of `placement` under the name `x`.
fn write(placement: DefinitionWriter) -> String {
  let written: WrittenDefinition = placement.finish();
  let mut text: String = String::new();

  assert!(written.get_issues().is_empty(), "{:?}", written.get_issues());
  written.write("x", &mut text);

  text
}

#[test]
fn writes_what_every_object_has_and_its_own_config_without_comments() {
  let mut door: AlifeObject = object(
    "Zat Door.01",
    "; a door\n[logic]\nactive = ph_door // shut\n\n[story_object]\nstory_id = zat_door\n[ph_door]\nlocked = true\n",
  );

  door.header.position = Vector3d::new(1.0, 2.0, 3.0);
  door.header.direction = Vector3d::new(0.0, std::f32::consts::FRAC_PI_2, -0.0);

  let (text, notes) = import(placed(vec![door, object("a_plain", "")]));

  assert_eq!(
    text,
    "[placement.shore.a_plain]\nentity = space_restrictor\nposition = 0, 0, 0\n\n[placement.shore.zat_door_01]\nentity = \
     space_restrictor\nposition = 1, 2, 3\nrotation = 0, 90, 0\nstory_id = zat_door\ncustom_data = \"[logic]\", \"active = \
     ph_door\", \"[ph_door]\", \"locked = true\"\n"
  );
  assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn writes_the_switching_only_where_the_entitys_differs() {
  const ONLINE: u32 = 1 << 1;
  const OFFLINE: u32 = 1 << 2;

  let mut objects: Vec<AlifeObject> = ["free", "kept_online", "kept_offline"]
    .map(|name| object(name, ""))
    .into();

  for (object, flags) in objects.iter_mut().zip([ONLINE | OFFLINE, ONLINE, OFFLINE]) {
    object.inherited.get_abstract_mut().expect("a restrictor has one").flags = flags;
  }

  let cover: AlifeObjectInherited = AlifeObjectInherited::SeSmartCover(Box::new(AlifeSmartCover {
    base: AlifeObjectSmartCover {
      base: AlifeObjectDynamic {
        base: AlifeObjectAbstract { flags: 0, ..get_base() },
      },
      shape: vec![Shape::Sphere(Sphere {
        center: Vector3d::ZERO,
        radius: 1.0,
      })],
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

  objects.push(object_of("cover", "smart_cover", cover));

  let mut kept_online: AlifeObjectAbstract = get_base();

  kept_online.flags = ONLINE;
  objects.push(object_of(
    "medal",
    "medal",
    AlifeObjectInherited::CseAlifeItem(Box::new(AlifeObjectItem {
      base: AlifeObjectDynamicVisual {
        base: kept_online,
        ..visual("medal")
      },
      ..item("medal", 1.0)
    })),
  ));

  let (text, _) = import(placed(objects));
  let switched: Vec<&str> = text
    .split("\n\n")
    .filter(|placement| placement.contains("switching"))
    .collect();

  assert_eq!(
    switched,
    [
      "[placement.shore.kept_offline]\nentity = space_restrictor\nposition = 0, 0, 0\nswitching = always_offline",
      "[placement.shore.medal]\nentity = medal\nposition = 0, 0, 0\nswitching = always_online\n",
    ]
  );
  assert!(!text.contains("volume"), "a smart cover is no space to be in: {text}");
}

/// Creates the packet of a climbable of `shape`.
fn create_climable(shape: Shape) -> AlifeObjectInherited {
  AlifeObjectInherited::CseAlifeObjectClimable(Box::new(AlifeObjectClimable {
    base: AlifeObjectShape {
      base: get_base(),
      shape: vec![shape],
    },
    game_material: String::new(),
  }))
}

#[test]
fn writes_a_ladder_into_the_files_read_with_its_level() {
  let cuboid: Shape = Shape::Box(Affine3d {
    x_axis: Vector3d::new(4.0, 0.0, 0.0),
    y_axis: Vector3d::new(0.0, 5.0, 0.0),
    z_axis: Vector3d::new(0.0, 0.0, 6.0),
    translation: Vector3d::ZERO,
  });
  let ladder = || {
    placed(vec![object_of(
      "stairs",
      "climable_object",
      create_climable(cuboid.clone()),
    )])
  };
  let (text, notes) = import_level(ladder());

  assert_eq!(
    text.trim_end(),
    "[placement.shore.stairs]\nentity = climable_object\nposition = 0, 0, 0\nladder.size = 8, 10, 12"
  );
  assert!(notes.is_empty(), "{notes:?}");
  assert_eq!(import_world(ladder()).0, "", "nothing in the files of the whole world");
}

#[test]
fn keeps_for_the_whole_world_what_offline_life_or_a_script_finds() {
  let create = |name: &str, section: &str, custom_data: &str| {
    let mut volume: AlifeObject = object(name, custom_data);

    volume.header.section = String::from(section);
    *volume.inherited.get_shapes_mut().expect("a restrictor has them") = vec![Shape::Sphere(Sphere {
      center: Vector3d::ZERO,
      radius: 5.0,
    })];

    volume
  };
  let list = |(text, _): (String, Vec<String>)| -> Vec<String> {
    text
      .lines()
      .filter(|line| line.starts_with('['))
      .map(String::from)
      .collect()
  };
  let objects = || {
    placed(vec![
      create("camp", "smart_terrain", ""),
      create("field", "space_restrictor", ""),
      create("quest", "quest_zone", ""),
      create("spot", "space_restrictor", "[story_object]\nstory_id = spot"),
      object_of("cover", "smart_cover", object("cover", "").inherited),
      object_of(
        "food",
        "medal",
        AlifeObjectInherited::CseAlifeItem(Box::new(item("food", 1.0))),
      ),
      lamp_object("lamp", lamp(&get_base(), u16::MAX)),
    ])
  };

  assert_eq!(
    list(import_world(objects())),
    [
      "[placement.shore.camp]",
      "[placement.shore.food]",
      "[placement.shore.quest]",
      "[placement.shore.spot]"
    ]
  );
  assert_eq!(
    list(import_level(objects())),
    [
      "[placement.shore.cover]",
      "[placement.shore.field]",
      "[placement.shore.lamp]"
    ]
  );
}

#[test]
fn leaves_out_what_a_new_game_takes_away() {
  let mut spawn: XraySpawn = create_spawn(
    placed(vec![
      object("barrel", ""),
      object("bread", ""),
      object_of("chest", "inventory_box", object("chest", "").inherited),
      object("door", ""),
    ]),
    Vec::new(),
  );

  spawn.released = HashMap::from_iter([
    (String::from("barrel"), LevelSpawnRelease::RemoveObjects),
    (String::from("bread"), LevelSpawnRelease::ReplaceItems),
    (String::from("chest"), LevelSpawnRelease::ReplaceItems),
  ]);

  let (text, notes) = import_file(&spawn, "levels/shore/placements.ltx");

  assert_eq!(
    text,
    "[placement.shore.door]\nentity = space_restrictor\nposition = 0, 0, 0\n"
  );
  assert_eq!(
    notes,
    [
      "[barrel]: is left out: a new game removes it",
      "[bread]: is left out: a new game puts another item in its place: place that one by hand",
    ]
  );
  assert_eq!(
    import_file(&spawn, "placements/shore.ltx").0,
    "[placement.shore.chest]\nentity = inventory_box\nposition = 0, 0, 0\n",
    "a box is never replaced"
  );
}

#[test]
fn writes_shapes_and_a_climbable_without_a_run() {
  let ball: Shape = Shape::Sphere(Sphere {
    center: Vector3d::new(1.0, 2.0, 3.0),
    radius: 5.0,
  });
  let create_box = |x_axis: Vector3d, z_axis: Vector3d| {
    Shape::Box(Affine3d {
      x_axis,
      y_axis: Vector3d::new(0.0, 5.0, 0.0),
      z_axis,
      translation: Vector3d::new(7.0, 8.0, 9.0),
    })
  };
  let cuboid: Shape = create_box(Vector3d::new(4.0, 0.0, 0.0), Vector3d::new(0.0, 0.0, 6.0));
  let turned: Shape = create_box(Vector3d::new(0.0, 0.0, 4.0), Vector3d::new(-6.0, 0.0, 0.0));
  let mirrored: Shape = create_box(Vector3d::new(4.0, 0.0, 0.0), Vector3d::new(0.0, 0.0, -6.0));
  let skewed: Shape = create_box(Vector3d::new(4.0, 0.0, 0.0), Vector3d::new(2.0, 0.0, 6.0));
  let flat: Shape = create_box(Vector3d::new(4.0, 0.0, 0.0), Vector3d::ZERO);
  let create_yard = |name: &str, shapes: Vec<Shape>| {
    let mut yard: AlifeObject = object(name, "");

    *yard.inherited.get_shapes_mut().expect("a restrictor has them") = shapes;

    yard
  };
  let yards = || {
    placed(vec![
      create_yard(
        "a_yard",
        vec![ball.clone(), flat.clone(), cuboid.clone(), turned.clone()],
      ),
      create_yard("b_mirrored", vec![mirrored.clone()]),
      create_yard("c_skewed", vec![skewed.clone()]),
      object_of("e_pole", "climable_object", create_climable(ball.clone())),
    ])
  };
  let (text, notes) = import(yards());
  let placements: Vec<&str> = text.trim_end().split("\n\n").collect();
  let [yard, mirrored, _, pole] = placements[..] else {
    panic!("four placements: {text}");
  };

  assert_eq!(
    yard,
    "[placement.shore.a_yard]\nentity = space_restrictor\nposition = 0, 0, 0\nvolume.shapes.1 = { center = [1, 2, 3], radius \
     = 5 }\nvolume.shapes.2 = { center = [7, 8, 9], size = [4, 5, 6] }\nvolume.shapes.3 = { center = [7, 8, 9], size = [4, 5, \
     6], rotation = [0, 90, 0] }"
  );
  assert!(
    mirrored.ends_with("volume.shapes.1 = { center = [7, 8, 9], size = [4, 5, 6] }"),
    "{mirrored}"
  );
  assert!(!pole.contains("ladder.size"), "{pole}");
  assert_eq!(
    notes,
    [
      "[placement.shore.a_yard] volume: loses a shape that has no inside",
      "[placement.shore.c_skewed] volume.shapes.1: is skewed in the spawn, and a box is not, so a corner of it moves by 0.64 \
       metres",
      "[placement.shore.e_pole] ladder: is left out: its climbable has no box with a run and a width",
    ]
  );
}

#[test]
fn writes_how_an_item_differs_from_a_new_one_a_weapon_by_its_update_packet() {
  let ammo = |name: &str, rounds: u16| {
    object_of(
      name,
      "ammo_pm",
      AlifeObjectInherited::CseAlifeItemAmmo(Box::new(AlifeObjectItemAmmo {
        base: item("ammo_pm.ogf", 1.0),
        ammo_left: 3,
        update_ammo_left: rounds,
      })),
    )
  };
  let (text, notes) = import(placed(vec![
    ammo("a_full", 20),
    ammo("b_rest", 7),
    ammo("b_too_many", 30),
    object_of(
      "c_medal",
      "medal",
      AlifeObjectInherited::CseAlifeItem(Box::new(item("other", 0.5))),
    ),
  ]));

  assert_eq!(
    text,
    "[placement.shore.a_full]\nentity = ammo_pm\nposition = 0, 0, 0\n\n[placement.shore.b_rest]\nentity = ammo_pm\nposition = \
     0, 0, 0\nitem.rounds = 7\n\n[placement.shore.b_too_many]\nentity = ammo_pm\nposition = 0, 0, 0\n\n[placement.shore.c_medal]\nentity = medal\nposition = 0, 0, 0\nvisual = \
     other\nitem.condition = 0.5\n"
  );
  assert_eq!(
    notes,
    ["[placement.shore.b_too_many] item.rounds: are 30 in the spawn, and 20 here, as it holds no more"]
  );

  let config: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "\
[rifle]
class = WP_AK74
ammo_mag_size = 30
grenade_launcher_status = 2
grenade_launcher_name = launcher
grenade_launcher_x = 0
grenade_launcher_y = 0
silencer_status = 0
scope_status = 1

[launcher]
class = WP_GLAUN

[knife]
class = WP_KNIFE
ammo_mag_size = 15
",
  )
  .expect("the configs");
  let reader: ConfigReader<'_> = ConfigReader::new(config.get_ltx());
  let items: ObjectSections<'_> = ObjectSections::read(&reader, |_| true, &mut Vec::new());
  let mounts: WeaponMountImport = WeaponMountImport::read(&reader, &items, &mut Vec::new());
  let entities: EntitySections<'_> = EntitySections::read(&reader, &mut Vec::new());
  let [rifle, knife] = ["rifle", "knife"].map(|name| entities.find(name).expect("an entity"));

  let write_loaded =
    |entity: &EntitySection<'_>, update_condition: u8, rounds: u16, ammo_type: u8, addons: u8, elapsed_grenades: u8| {
      let mut placement: DefinitionWriter = DefinitionWriter::new::<PlacementDefinition>();
      let mut notes: Vec<DefinitionImportNote> = Vec::new();
      let weapon: AlifeObjectInherited = AlifeObjectInherited::CseAlifeItemWeapon(Box::new(AlifeObjectItemWeapon {
        base: item("weapons\\ak74.ogf", 0.5),
        ammo_current: 90,
        ammo_elapsed: 3,
        weapon_state: 0,
        addon_flags: 0,
        ammo_type: 0,
        elapsed_grenades,
        update_condition,
        update_weapon_flags: 0,
        update_ammo_elapsed: rounds,
        update_addon_flags: addons,
        update_ammo_type: ammo_type,
        update_weapon_state: 0,
        update_zoom: 0,
      }));

      PlacedItemImport::write(&mut placement, "rifle", &weapon, entity, &mounts, &mut notes);

      (write(placement), notes.len())
    };
  let write_weapon = |entity: &EntitySection<'_>, update_condition: u8, rounds: u16, ammo_type: u8, addons: u8| {
    write_loaded(entity, update_condition, rounds, ammo_type, addons, 0)
  };

  assert_eq!(
    write_loaded(rifle, u8::MAX, 30, 0, 2, 1).1,
    1,
    "a grenade in the launcher"
  );
  assert_eq!(
    write_loaded(rifle, u8::MAX, 30, 0, 2, 0b0100_0000).1,
    0,
    "a type of none"
  );

  assert_eq!(
    write_weapon(rifle, 0, 30, 1, 2),
    (
      String::from("[placement.x]\nitem.condition = 0\nitem.rounds = 30\nitem.fitted = launcher\n"),
      1
    )
  );
  assert_eq!(
    write_weapon(rifle, u8::MAX, 45, 0, 7),
    (
      String::from("[placement.x]\nitem.rounds = 30\nitem.fitted = launcher\n"),
      1
    ),
    "a rifle of 30 rounds with a built-in scope that takes no silencer"
  );
  assert_eq!(
    write_weapon(rifle, u8::MAX, 0, 0, 0),
    (String::from("[placement.x]\n"), 0),
    "a full weapon's byte unpacks just under 1"
  );
  assert_eq!(
    write_weapon(knife, u8::MAX, 15, 0, 0),
    (String::from("[placement.x]\n"), 0),
    "nothing is loaded in a knife"
  );
}

#[test]
fn writes_who_a_creature_is_where_its_section_does_not_say() {
  let system: ConfigFile = ConfigFile::parse(
    "system.ltx",
    "[game_relations]\ncommunities = actor, 0, dolg, 1\n[communities_relations]\nactor = 0, 0\ndolg = 0, 0\n",
  )
  .expect("the config");
  let relations: RelationImport = RelationImport::read(&ConfigReader::new(system.get_ltx()), &mut Vec::new());
  let write_character = |trader: &AlifeObjectTraderAbstract, section: &Section| {
    let mut placement: DefinitionWriter = DefinitionWriter::new::<PlacementDefinition>();
    let written: Result<(), String> = PlacementImport::write_character(&mut placement, trader, section, &relations);

    (write(placement), written)
  };
  let trader: AlifeObjectTraderAbstract = AlifeObjectTraderAbstract {
    money: 0,
    specific_character: String::new(),
    trader_flags: 3,
    character_profile: String::from("sim_default_stalker_0"),
    community_index: u32::MAX,
    rank: 0x8000_0001,
    reputation: 0x8000_0001,
    character_name: String::new(),
    dead_body_can_take: 1,
    dead_body_closed: 0,
  };
  let mut section: Section = Section::default();

  assert_eq!(
    write_character(
      &AlifeObjectTraderAbstract {
        specific_character: String::from("zat_noah"),
        rank: 300,
        reputation: (-20_i32).cast_unsigned(),
        community_index: 1,
        ..trader.clone()
      },
      &section
    ),
    (
      String::from(
        "[placement.x]\ncharacter.profile = sim_default_stalker_0\ncharacter.id = zat_noah\n\
         character.rank = 300\ncharacter.reputation = -20\ncharacter.faction = dolg\n"
      ),
      Ok(())
    )
  );

  section.insert("character_profile", "sim_default_stalker_0");

  assert_eq!(
    write_character(&trader, &section),
    (String::from("[placement.x]\n"), Ok(()))
  );
  assert_eq!(
    write_character(
      &AlifeObjectTraderAbstract {
        community_index: 2,
        ..trader
      },
      &section
    ),
    (
      String::from("[placement.x]\n"),
      Err(String::from("is left out: no definition is imported for 'community 2'"))
    )
  );
}

#[test]
fn notes_what_it_leaves_out() {
  let mut held: AlifeObject = object("held", "");
  let mut unknown: AlifeObject = object("unknown", "");
  let mut stray: SpawnPlacedObjects = placed(vec![
    object("a b", ""),
    object("a_b", ""),
    object("broken", "[story_object\nstory_id = lost\n"),
    object("quoted", "[logic]\ntext = \"hello\"\n"),
  ]);

  held.header.parent_id = 41;
  unknown.header.section = String::from("nothing");
  stray
    .objects
    .extend(placed(vec![held, unknown, object("off", "")]).objects);
  stray.objects[6].level = None;
  stray.objects.push(SpawnPlacedObject {
    object: object_of(
      "point",
      "space_restrictor",
      AlifeObjectInherited::CseAlifeGraphPoint(Box::new(AlifeGraphPoint {
        connection_point_name: String::new(),
        connection_level_name: String::new(),
        location0: 0,
        location1: 0,
        location2: 0,
        location3: 0,
      })),
    ),
    level: Some(108),
  });

  let (text, notes) = import(stray);
  let placed: Vec<&str> = text.lines().filter(|line| line.starts_with('[')).collect();

  assert_eq!(
    placed,
    [
      "[placement.shore.a_b]",
      "[placement.shore.broken]",
      "[placement.shore.point]",
      "[placement.shore.quoted]"
    ]
  );
  assert_eq!(notes.len(), 6, "{notes:#?}");

  for told in [
    "[a_b]: is left out: another object takes the name [placement.shore.a_b]",
    "[placement.shore.broken] custom_data: is left out: it does not parse",
    "[placement.shore.quoted] custom_data: is left out: it has a quote",
    "[held]: is left out: another object holds it",
    "[unknown]: is left out: its section [nothing] gives no entity",
    "[off]: is left out: it stands on no level",
  ] {
    assert!(notes.iter().any(|note| note.contains(told)), "{told}: {notes:#?}");
  }
}

#[test]
fn notes_a_creature_placed_dead() {
  let crow: AlifeObjectCreature = AlifeObjectCreature {
    base: visual("crow"),
    team: 0,
    squad: 0,
    group: 0,
    health: 0.0,
    dynamic_out_restrictions: Vec::new(),
    dynamic_in_restrictions: Vec::new(),
    killer_id: u16::MAX,
    game_death_time: 0,
    update_health: 0.0,
    update_timestamp: 0,
    update_flags: 0,
    update_position: Vector3d::ZERO,
    update_model_yaw: 0.0,
    update_torso_yaw: 0.0,
    update_torso_pitch: 0.0,
    update_torso_roll: 0.0,
    update_team: 0,
    update_squad: 0,
    update_group: 0,
  };
  let (text, notes) = import(placed(vec![object_of(
    "crow",
    "crow",
    AlifeObjectInherited::CseAlifeCreatureCrow(Box::new(crow)),
  )]));

  assert_eq!(text, "[placement.shore.crow]\nentity = crow\nposition = 0, 0, 0\n");
  assert_eq!(
    notes,
    ["[placement.shore.crow]: has a health of 0 in the spawn, and starts with a full one"]
  );
}

#[test]
fn keeps_out_the_config_of_an_entity_that_an_object_in_a_spawn_never_reads() {
  let [bare, commented, storied, own] = [
    ("a_bare", ""),
    ("b_commented", "; nothing\n"),
    ("c_storied", "[story_object]\nstory_id = camp\n"),
    ("d_own", "[logic]\n"),
  ]
  .map(|(name, custom_data)| {
    let mut object: AlifeObject = object(name, custom_data);

    object.header.section = String::from("camp_zone");

    object
  });
  let (text, notes) = import(placed(vec![bare, commented, storied, own]));
  let texts: Vec<&str> = text
    .lines()
    .filter_map(|line| line.strip_prefix("custom_data = "))
    .collect();

  assert_eq!(
    texts,
    ["\"[none]\"", "\"[none]\"", "\"[none]\"", "\"[logic]\""],
    "{text}"
  );
  assert!(notes.is_empty(), "{notes:?}");
}

#[test]
fn leaves_out_only_the_objects_that_the_game_would_refuse() {
  let mut nowhere: AlifeObject = object("a_nowhere", "");

  nowhere.header.position.x = f32::NAN;

  let (text, notes) = import(placed(vec![nowhere, object("Volume", ""), object("sound", "")]));

  assert_eq!(
    text,
    "[placement.shore.sound]\nentity = space_restrictor\nposition = 0, 0, 0\n"
  );
  assert_eq!(notes.len(), 2, "{notes:?}");
  assert!(notes[0].starts_with("[a_nowhere]: is left out: "), "{notes:?}");
  assert!(
    notes[1].starts_with("[Volume]: is left out: [placement.shore.volume] would be a part of a placement"),
    "{notes:?}"
  );
}

#[test]
fn writes_the_light_of_a_lamp_that_x_ray_lights() {
  const R2: u16 = AlifeObjectHangingLamp::FLAG_R2;

  let create = |light_flags: u16| lamp(&get_base(), light_flags);
  let (text, notes) = import(placed(vec![
    lamp_object("a_dark", create(0)),
    lamp_object(
      "b_broken",
      AlifeObjectHangingLamp {
        health: 0.0,
        ..create(R2)
      },
    ),
    lamp_object("c_point", create(R2)),
    lamp_object(
      "d_short",
      AlifeObjectHangingLamp {
        main_range: 0.0,
        ..create(R2)
      },
    ),
    lamp_object(
      "e_spot",
      create(
        R2 | AlifeObjectHangingLamp::FLAG_SPOT
          | AlifeObjectHangingLamp::FLAG_CAST_SHADOW
          | AlifeObjectHangingLamp::FLAG_POINT_AMBIENT
          | AlifeObjectHangingLamp::FLAG_VOLUMETRIC,
      ),
    ),
    lamp_object("f_bare", {
      let mut bare: AlifeObjectHangingLamp = create(R2 | AlifeObjectHangingLamp::FLAG_POINT_AMBIENT);

      bare.base.visual_name.clear();
      bare
    }),
  ]));
  let lamps: Vec<&str> = text
    .trim_end()
    .split("\n\n")
    .map(|lamp| {
      lamp
        .split_once("position = 0, 0, 0")
        .expect("a position")
        .1
        .trim_start()
    })
    .collect();

  assert_eq!(
    lamps,
    [
      "",
      "visual = lamp",
      "visual = lamp\nlight.color = 1, 0.2, 0\nlight.intensity = 0.5\nlight.range = 6\nlight.bone = bone_lamp\n\
       light.animation = light\\idle",
      "visual = lamp",
      "visual = lamp\nlight.type = spot\nlight.color = 1, 0.2, 0\nlight.intensity = 0.5\nlight.range = 6\nlight.bone = \
       bone_lamp\nlight.animation = light\\idle\nlight.cone_angle = 90\nlight.projector = lights\\spot\n\
       light.casts_shadows = true\nlight.shafts.intensity = 0.5\nlight.ambient.intensity = 0.25\nlight.ambient.range = \
       2\nlight.ambient.bone = bone_omni",
      "light.color = 1, 0.2, 0\nlight.intensity = 0.5\nlight.range = 6\nlight.animation = light\\idle\n\
       light.ambient.intensity = 0.25\nlight.ambient.range = 2",
    ]
  );
  assert_eq!(
    notes,
    ["[placement.shore.d_short] light: is left out: its lamp has no range, no cone or a brightness below 0"]
  );
}
