//! Objects that definitions place in the levels.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::DefinitionLoader;
use xrf_game_graph::{GraphLevel, WorldGraph};
use xrf_game_inventory::ItemPart;
use xrf_game_objects::{
  ObjectBox, ObjectId, ObjectItem, ObjectRegistry, ObjectSwitching, ObjectVisual, Placement, PlacementKey, Placements,
  StoryId,
};
use xrf_game_volumes::LevelVolume;
use xrf_math::glam::Vec3;
use xrf_visual::ObjectLight;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, create_loader, read_definitions, read_level_contents};
use crate::fixtures::fixture_states::graph_named;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_placements::GamePlacements;
use crate::spawn::level::level_contents::LevelContents;
use crate::spawn::placement::placement_lights::PlacementLights;
use crate::spawn::placement_parts::PlacementParts;

const ENTITIES: &str = "\
[item.medkit]
type = consumable
weight = 1
cost = 1

[entity.medkit]
item = medkit

[entity.space_restrictor]

[entity.safe]
is_inventory_box = true

[entity.barrel]

[creature.wolf]
type = monster

[entity.wolf]
creature = wolf

[creature.actor]
type = actor

[creature_inventory.actor]
max_weight = 50

[entity.actor]
creature = actor
inventory = actor

[entity.smart_terrain]
is_smart_terrain = true

[entity.launcher]
item = launcher

[item.launcher]
type = launcher
weight = 1
cost = 1
";

const CAMP: &str = "\
[placement.zaton.old_camp]
entity = space_restrictor
position = 1, 2, 3
rotation = 0, 90, 0
story_id = zat_old_camp
volume.shapes.1.radius = 5
volume.shapes.2 = { size = [2, 4, 6], center = [0, 2, 0] }
";

fn graph() -> WorldGraph {
  graph_named("Zaton", "jupiter")
}

/// Places what `definitions` place, none of it left out.
fn place(definitions: &GameDefinitions) -> GamePlacements {
  let placed: GamePlacements = definitions.place(&graph());

  assert!(placed.left_out.is_empty(), "{:?}", placed.left_out);

  placed
}

fn read(placements: &str) -> GameDefinitions {
  read_definitions(&format!("{ENTITIES}\n{placements}"))
}

fn list_issues(placements: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = create_loader(&format!("{ENTITIES}\n{placements}"));

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn places_an_object_with_its_volume_on_the_level_its_name_gives() {
  let definitions: GameDefinitions = read(CAMP);
  let GamePlacements { placements, .. } = place(&definitions);
  let graph: WorldGraph = graph();
  let level: &GraphLevel = graph.find_level("zaton").expect("the level");
  let camp: &Placement = placements.iter().next().expect("the camp");

  assert_eq!(camp.key.as_str(), "zaton.old_camp");
  assert_eq!(camp.name, "old_camp");
  assert_eq!(camp.level, level.id);
  assert_eq!(camp.story_id, Some(StoryId::new("zat_old_camp")));
  assert_eq!(camp.position, Vec3::new(1.0, 2.0, 3.0));
  assert!(camp.direction.abs_diff_eq(Vec3::Y * FRAC_PI_2, 1e-6));
  assert_eq!(camp.game_vertex, graph.find_nearest_on_level(level.id, camp.position));
  assert!(camp.game_vertex.is_some());

  let volumes: Vec<LevelVolume> = definitions.create_volumes("zaton", &LevelContents::default());

  assert_eq!(volumes.len(), 1);
  assert_eq!(volumes[0].placement, camp.key);
  assert_eq!(volumes[0].shapes.len(), 2, "a ball and a box");
  assert!(volumes[0].contains(Vec3::new(1.0, 2.0, 7.9)));
  assert!(
    definitions
      .create_volumes("jupiter", &LevelContents::default())
      .is_empty()
  );
}

#[test]
fn places_an_object_with_the_parts_its_definition_gives() {
  let definitions: GameDefinitions = read(
    "\
[placement.zaton.medkit]
entity = medkit
position = 0, 0, 0
visual = medkit_open.ogf
switching = always_online
item.condition = 0.5

[placement.zaton.safe]
entity = safe
position = 0, 0, 0
custom_data = \"[logic]\", \"cfg = scripts\\safe.ltx\"
",
  );

  let placed: GamePlacements = place(&definitions);
  let key = |name: &str| PlacementKey::new(Some("zaton"), name).expect("a key");
  let custom_data: Vec<Option<&str>> = placed
    .placements
    .iter()
    .map(|placement| placement.custom_data.as_deref())
    .collect();

  assert_eq!(custom_data, [None, Some("[logic]\ncfg = scripts\\safe.ltx")]);
  assert_eq!(
    placed.parts,
    PlacementParts {
      items: HashMap::from_iter([(
        key("medkit"),
        ItemPart {
          condition: Some(0.5),
          ..ItemPart::default()
        },
      )]),
      visuals: HashMap::from_iter([(key("medkit"), ObjectVisual::of_name("medkit_open").expect("a model"))]),
      ..PlacementParts::default()
    }
  );

  let objects: ObjectRegistry = placed
    .create_objects(&definitions, &TextConfigSource::new("", &[]))
    .expect("created");
  let [medkit, safe]: [ObjectId; 2] =
    ["medkit", "safe"].map(|name| objects.find_by_placement(key(name).as_str()).expect("placed"));

  assert_eq!(objects.get_items().get(medkit), Some(&ObjectItem { condition: 0.5 }));
  assert_eq!(
    objects.get_records().get(medkit).map(|record| record.switching),
    Some(ObjectSwitching::AlwaysOnline)
  );
  assert_eq!(
    objects.get_boxes().get(safe),
    Some(&ObjectBox::default()),
    "as its entity says"
  );
}

#[test]
fn reads_a_ladder_with_its_level_of_an_entity_of_the_game() {
  let (contents, issues) = read_level_contents(
    "[placement.zaton.stairs]\nentity = barrel\nposition = 1, 2, 3\nrotation = 0, 90, 0\nladder.size = 1, 4, 0.5\n",
    "zaton",
    &read(""),
  );
  let placements: Placements = contents.place(&graph()).placements;
  let stairs: &Placement = placements.iter().next().expect("the ladder");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(placements.len(), 1);
  assert_eq!(stairs.key.as_str(), "zaton.stairs");
  assert_eq!(stairs.level, graph().find_level("zaton").expect("the level").id);
  assert_eq!(contents.ladders.len(), 1);
  assert_eq!(contents.ladders[0].placement, stairs.key);
}

#[test]
fn reads_a_volume_with_its_level_beside_those_of_the_whole_world() {
  let game: GameDefinitions = read(CAMP);
  let (contents, issues) = read_level_contents(
    "[placement.zaton.fire]\nentity = space_restrictor\nposition = 50, 0, 0\nvisual = fire\nvolume.shapes.1.radius = 2\n",
    "zaton",
    &game,
  );
  let volumes: Vec<LevelVolume> = game.create_volumes("zaton", &contents);
  let names: Vec<&str> = volumes.iter().map(|volume| volume.placement.get_name()).collect();
  let placed: GamePlacements = contents.place(&graph());
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  game.entities.place_level_objects(&mut objects, &placed);

  let fire: ObjectId = objects.find_by_placement("zaton.fire").expect("the fire");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(names, ["old_camp", "fire"]);
  assert_eq!(objects.get_visuals().get(fire), ObjectVisual::of_name("fire").as_ref());
}

#[test]
fn refuses_in_the_files_of_a_level_what_does_not_belong_to_it_alone() {
  let game: GameDefinitions = read(&format!("{CAMP}\n[entity.squad]\nalife.schedule = group\n"));
  let ladder =
    |header: &str, fields: &str| format!("[placement.{header}]\nposition = 0, 0, 0\nladder.size = 1, 4, 0.5\n{fields}");

  for (text, told) in [
    (ladder("stairs", "entity = barrel"), "is not named by its level"),
    (
      ladder("jupiter.stairs", "entity = barrel"),
      "is on the level 'jupiter', but stands in the files of 'zaton'",
    ),
    (
      ladder("zaton.old_camp", "entity = barrel"),
      "is among the placements of the whole world too",
    ),
    (
      ladder("zaton.stairs", "entity = barrel\nstory_id = zat_old_camp"),
      "'zat_old_camp' is the story id of [placement.zaton.old_camp] too",
    ),
    (ladder("zaton.stairs", "entity = barel"), "barel"),
    (ladder("zaton.stairs", "entity = safe"), "which is there on every level"),
    (ladder("zaton.stairs", "entity = wolf"), "which is there on every level"),
    (
      ladder("zaton.stairs", "entity = squad"),
      "which is there on every level",
    ),
    (
      ladder("zaton.stairs", "entity = smart_terrain"),
      "which is there on every level",
    ),
    (
      String::from("[placement.zaton.kit]\nentity = medkit\nposition = 0, 0, 0\nvolume.shapes.1.radius = 1\n"),
      "which is there on every level",
    ),
  ] {
    let (_, issues): (LevelContents, Vec<String>) = read_level_contents(&text, "zaton", &game);

    assert_eq!(issues.len(), 1, "{told}: {issues:?}");
    assert!(issues[0].contains(told), "{told}: {issues:?}");
  }
}

#[test]
fn gives_lights_by_the_key_of_their_object_whether_of_a_level_or_of_the_world() {
  let text: &str = "\
[placement.zaton.dark]
entity = barrel
position = 0, 0, 0

[placement.zaton.lamp]
entity = barrel
position = 1, 2, 3
visual = lamp
light = { range = 6, bone = bone_lamp }
";
  let (contents, issues): (LevelContents, Vec<String>) = read_level_contents(text, "zaton", &read(""));
  let find = |lights: &PlacementLights, name: &str| -> Option<(String, f32)> {
    let light: &Arc<ObjectLight> = lights.find(&PlacementKey::new(Some("zaton"), name).expect("a key"))?;

    Some((light.bone.clone(), light.range))
  };

  assert!(issues.is_empty(), "{issues:?}");

  for lights in [read(text).placements.create_lights(), (*contents.lights).clone()] {
    assert_eq!(find(&lights, "lamp"), Some((String::from("bone_lamp"), 6.0)));
    assert_eq!(find(&lights, "dark"), None);
  }
}

#[test]
fn turns_a_box_with_its_object_and_by_its_own_rotation() {
  let volumes: Vec<LevelVolume> = read(
    "\
[placement.zaton.gate]
entity = space_restrictor
position = 10, 0, 10
rotation = 0, 90, 0
volume.shapes.1 = { size = [2, 2, 8], center = [0, 0, 4] }

[placement.zaton.pole]
entity = space_restrictor
position = 0, 0, 0
volume.shapes.1 = { size = [1, 1, 20], rotation = [0, 30, 0] }

[placement.zaton.ramp]
entity = space_restrictor
position = 0, 0, 0
volume.shapes.1 = { size = [1, 1, 20], rotation = [30, 0, 0] }
",
  )
  .create_volumes("zaton", &LevelContents::default());
  let is_inside = |index: usize, x: f32, y: f32, z: f32| volumes[index].contains(Vec3::new(x, y, z));
  let (gate, pole, ramp): (usize, usize, usize) = (0, 1, 2);

  assert!(is_inside(gate, 4.0, 0.0, 10.0), "its far end is to the left");
  assert!(!is_inside(gate, 16.0, 0.0, 10.0));
  assert!(!is_inside(gate, 10.0, 0.0, 16.0));
  assert!(
    is_inside(pole, -4.0, 0.0, 6.93),
    "a positive heading turns it to the left"
  );
  assert!(!is_inside(pole, 4.0, 0.0, 6.93));
  assert!(is_inside(ramp, 0.0, 4.0, 6.93), "a positive pitch raises its far end");
  assert!(!is_inside(ramp, 0.0, -4.0, 6.93));
}

#[test]
fn leaves_out_a_placement_on_a_level_the_graph_lacks() {
  let placed: GamePlacements = read(
    "\
[placement.jupitr.bandage]
entity = medkit
position = 0, 0, 0

[placement.jupitr.medkit]
entity = medkit
position = 0, 0, 0

[placement.zaton.medkit]
entity = medkit
position = 0, 0, 0
",
  )
  .place(&graph());

  assert_eq!(
    placed.left_out,
    ["[placement.jupitr.*] is left out, 2 in all: the world graph has no level 'jupitr'; did you mean 'jupiter'?"]
  );
  assert_eq!(placed.placements.len(), 1);
}

#[test]
fn moves_and_removes_a_placement_by_a_patch_of_a_later_layer() {
  let layers: [DefinitionLayer; 2] = [
    format!("{ENTITIES}\n{CAMP}\n[placement.zaton.medkit]\nentity = medkit\nposition = 0, 0, 0\n"),
    String::from("![placement.zaton.old_camp]\nposition = 4, 5, 6\n\n!![placement.zaton.medkit]\n"),
  ]
  .map(|text| DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("definitions.ltx"),
      bytes: text.into_bytes(),
    }],
  });
  let mut loader: DefinitionLoader = DefinitionLoader::new(GameDefinitions::list_kinds(), &layers);
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, None);

  assert_eq!(loader.finish().count_failures(), 0);

  let GamePlacements { placements, .. } = place(&definitions);
  let positions: Vec<(&str, Vec3)> = placements
    .iter()
    .map(|placement| (placement.key.as_str(), placement.position))
    .collect();

  assert_eq!(positions, [("zaton.old_camp", Vec3::new(4.0, 5.0, 6.0))]);
  assert_eq!(
    definitions.create_volumes("zaton", &LevelContents::default()).len(),
    1,
    "what the patch does not name stays"
  );
}

#[test]
fn reports_the_placements_that_do_not_read() {
  let issues: Vec<String> = list_issues(&format!(
    "{RIFLE_DEFINITIONS}{RIFLE_HUD}{DAMAGE_TYPES}{}",
    "\
[entity.addon]
item = addon

[item.addon]
type = attachment
weight = 1
cost = 1
equip_types = silencer

[equip_type.silencer]

[slot.silencer_mount]
order = 200
takes = silencer

[item.wpn_ak74.slots]
silencer_mount = 1

[placement.camp]
entity = medkit
position = 0, 0, 0

[placement.zaton.old.camp]
entity = medkit
position = 0, 0, 0
story_id = supplies

[placement.zaton.other]
entity = medkit
position = 0, 0, 0
story_id = supplies

[placement.zaton.wolf]
entity = wolf
position = 0, 0, 0
character.rank = 300

[placement.jupiter.smart]
entity = smart_terrain
position = 0, 0, 0

[placement.zaton.smart]
entity = smart_terrain
position = 0, 0, 0

[placement.zaton.gear]
entity = medkit
position = 0, 0, 0
item = { rounds = 5, fitted = [addon] }
visual = .ogf
custom_data = \"[story_object]\", \"story_id = gear\"

[placement.zaton.rifle]
entity = wpn_ak74
position = 0, 0, 0
item = { rounds = 31, fitted = [addon, addon, medkit, wolf] }
ladder.size = 1, 4, 0

[placement.zaton.launcher]
entity = launcher
position = 0, 0, 0
item.rounds = 1

[placement.zaton.dog]
entity = wolf
position = 0, 0, 0
visual = wolf
light = { range = 1, bone = bip01_head, ambient = { range = 1, bone = bip01_head } }

[placement.zaton.zone]
entity = space_restrictor
position = 0, 0, 0
item.condition = 0.5
custom_data = \"[logic\"
switching = group
light = { range = 1, bone = lamp }
ladder.size = 0, 4, 0
volume.shapes.1 = { radius = 1, rotation = [0, 90, 0] }
volume.shapes.2 = { radius = 1, size = [1, 1, 1] }
volume.shapes.3 = { center = [1, 1, 1] }
",
  ));

  for told in [
    "[placement.camp]: is not named by its level and one name of its own",
    "[placement.zaton.old.camp]: is not named by its level and one name of its own",
    "'supplies' is the story id of [placement.zaton.old.camp] too",
    "[placement.zaton.wolf] character: is for an actor or a stalker, which 'wolf' is not",
    "[placement.zaton.smart] entity: is a smart terrain, and so is [placement.jupiter.smart] of the same name",
    "[placement.zaton.gear] item.rounds: is for a weapon or ammo, which 'medkit' is not",
    "[placement.zaton.gear] item.fitted: is for an item with slots and no container, which 'medkit' is not",
    "[placement.zaton.rifle] item.rounds: is 31, and 'wpn_ak74' holds 30",
    "[placement.zaton.rifle] item.fitted: names 'wolf', an entity that is no item",
    "[placement.zaton.rifle] item.fitted: has 'addon', for which 'wpn_ak74' has no place left",
    "[placement.zaton.rifle] item.fitted: has 'medkit', for which 'wpn_ak74' has no place left",
    "[placement.zaton.rifle] ladder: is on 'wpn_ak74', an item, which could be taken away",
    "[placement.zaton.zone] ladder.size: needs two sides above 0",
    "[placement.zaton.zone] ladder: is read with its level: put the placement in a file under definitions\\levels",
    "[placement.zaton.zone] switching: is for a squad",
    "[placement.zaton.zone] light.bone: is a bone of the visual, and it has none",
    "[placement.zaton.dog] light.bone: is of a creature",
    "[placement.zaton.dog] light.ambient.bone: is of a creature",
    "volume.shapes.1.rotation: is for a box",
    "[placement.zaton.gear] visual: names no model",
    "[placement.zaton.gear] custom_data: gives a story id: write it as the placement's story_id",
    "[placement.zaton.zone] item.condition: is for an item, which 'space_restrictor' is not",
    "[placement.zaton.zone] custom_data: does not parse: ",
    "volume.shapes.2: takes either a radius or a size",
    "volume.shapes.3: takes either a radius or a size",
  ] {
    assert!(issues.iter().any(|issue| issue.contains(told)), "{told}: {issues:#?}");
  }

  assert_eq!(issues.len(), 26, "{issues:#?}");
}
