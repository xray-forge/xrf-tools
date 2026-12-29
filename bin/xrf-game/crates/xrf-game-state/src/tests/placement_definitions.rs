//! Objects that definitions place beside those of the spawn.

use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;

use uuid::Uuid;
use xrf_collections::{BTreeSet, HashMap};
use xrf_error::XrfResult;
use xrf_game_definition::{DefinitionLayer, DefinitionLoader, DefinitionSource};
use xrf_game_graph::{GamePatrols, GraphLevel, WorldGraph};
use xrf_game_inventory::ItemPart;
use xrf_game_movement::LadderPart;
use xrf_game_objects::{
  EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectItem, ObjectRegistry, ObjectSwitching, ObjectVisual,
  Placement, PlacementKey, Placements, StoryId,
};
use xrf_game_volumes::{LevelVolumes, SpawnVolumes, VolumePartShape};
use xrf_math::glam::{Mat3, Vec3};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::graph_named;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_spawn::GameSpawn;
use crate::spawn::game_spawn_start::GameSpawnStart;
use crate::spawn::placement::placement_report::PlacementReport;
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

fn spawn() -> GameSpawn {
  GameSpawn {
    guid: Uuid::nil(),
    placements: Placements::default(),
    parts: PlacementParts::default(),
    graph: graph_named("Zaton", "jupiter"),
    patrols: GamePatrols::default(),
  }
}

fn read(placements: &str) -> GameDefinitions {
  read_definitions(&format!("{ENTITIES}\n{placements}"))
}

fn list_issues(placements: &str) -> Vec<String> {
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    GameDefinitions::list_kinds(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("definitions.ltx"),
        bytes: format!("{ENTITIES}\n{placements}").into_bytes(),
      }],
    }],
  );

  GameDefinitions::read(&mut loader, None);
  loader.finish().iter().map(ToString::to_string).collect()
}

#[test]
fn places_an_object_with_its_volume_on_the_level_its_name_gives() {
  let mut spawn: GameSpawn = spawn();

  assert_eq!(read(CAMP).placements.place_in(&mut spawn), PlacementReport::default());

  let graph: &WorldGraph = &spawn.graph;
  let level: &GraphLevel = graph.find_level("zaton").expect("the level");
  let camp: &Placement = spawn.placements.iter().next().expect("the camp");

  assert_eq!(camp.key.as_str(), "zaton.old_camp");
  assert_eq!(camp.name, "old_camp");
  assert_eq!(camp.level, Some(level.id));
  assert_eq!(camp.story_id, Some(StoryId::new("zat_old_camp")));
  assert_eq!(camp.position, Vec3::new(1.0, 2.0, 3.0));
  assert!(camp.direction.abs_diff_eq(Vec3::Y * FRAC_PI_2, 1e-6));
  assert_eq!(camp.game_vertex, graph.find_nearest_on_level(level.id, camp.position));
  assert!(camp.game_vertex.is_some());
  assert_eq!(
    spawn.parts.volumes[&camp.key].shapes,
    [
      VolumePartShape::Sphere {
        center: Vec3::ZERO,
        radius: 5.0,
      },
      VolumePartShape::Box {
        center: Vec3::new(0.0, 2.0, 0.0),
        sides: Mat3::from_diagonal(Vec3::new(2.0, 4.0, 6.0)),
      },
    ]
  );

  let volumes: SpawnVolumes = SpawnVolumes::of_placements(&spawn.placements, &spawn.parts.volumes);

  assert_eq!(
    volumes.get_names(),
    &BTreeSet::from_iter([String::from("old_camp")]),
    "as rules ask for it"
  );
}

#[test]
fn places_an_object_with_the_parts_its_definition_gives() {
  let mut spawn: GameSpawn = spawn();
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

[placement.zaton.stairs]
entity = barrel
position = 0, 0, 0
ladder.size = 1, 4, 0.5
",
  );

  assert_eq!(definitions.placements.place_in(&mut spawn), PlacementReport::default());

  let key = |name: &str| PlacementKey::new(Some("zaton"), name).expect("a key");
  let custom_data: Vec<Option<&str>> = spawn
    .placements
    .iter()
    .map(|placement| placement.custom_data.as_deref())
    .collect();

  assert_eq!(custom_data, [None, Some("[logic]\ncfg = scripts\\safe.ltx"), None]);
  assert_eq!(
    spawn.parts,
    PlacementParts {
      items: HashMap::from_iter([(
        key("medkit"),
        ItemPart {
          condition: Some(0.5),
          ..ItemPart::default()
        },
      )]),
      visuals: HashMap::from_iter([(key("medkit"), ObjectVisual::of_name("medkit_open").expect("a model"))]),
      ladders: HashMap::from_iter([(
        key("stairs"),
        LadderPart {
          size: Vec3::new(1.0, 4.0, 0.5),
        },
      )]),
      ..PlacementParts::default()
    }
  );

  let objects: ObjectRegistry = spawn.create_objects(&definitions);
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
fn turns_a_box_with_its_object_and_by_its_own_rotation() {
  let mut spawn: GameSpawn = spawn();

  read(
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
  .placements
  .place_in(&mut spawn);

  let level: Option<&GraphLevel> = spawn.graph.find_level("zaton");
  let volumes: Arc<LevelVolumes> =
    SpawnVolumes::of_placements(&spawn.placements, &spawn.parts.volumes).get(level.map(|level| level.id));
  let is_inside = |index: usize, x: f32, y: f32, z: f32| volumes.get_volumes()[index].contains(Vec3::new(x, y, z));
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
fn leaves_out_a_placement_on_a_level_the_spawn_lacks() {
  let definitions: GameDefinitions = read(
    "\
[placement.jupitr.medkit]
entity = medkit
position = 0, 0, 0

[placement.zaton.medkit]
entity = medkit
position = 0, 0, 0
",
  );
  let mut spawn: GameSpawn = spawn();

  assert_eq!(
    definitions.placements.place_in(&mut spawn),
    PlacementReport {
      left_out: vec![String::from(
        "[placement.jupitr.medkit] is left out: the spawn has no level 'jupitr'; did you mean 'jupiter'?"
      )],
      refused: Vec::new(),
    }
  );
  assert_eq!(spawn.placements.len(), 1);
}

#[test]
fn refuses_a_new_game_but_no_saved_one_for_an_object_the_spawn_already_places() {
  let actor: PlacementKey = PlacementKey::new(Some("zaton"), "actor").expect("a key");
  let start = |placements: &str, is_saved: bool| -> XrfResult<GameSpawnStart> {
    let mut spawn: GameSpawn = spawn();

    spawn.placements.add(Placement {
      key: actor.clone(),
      level: spawn.graph.find_level("zaton").map(|level| level.id),
      story_id: Some(StoryId::new("hero")),
      holder: None,
      entity: EntityName::new("actor"),
      name: String::from("actor"),
      position: Vec3::ZERO,
      direction: Vec3::ZERO,
      game_vertex: None,
      switching: None,
      custom_data: None,
    })?;
    spawn.parts.creatures = HashMap::from_iter([(actor.clone(), ObjectCreature { health: 1.0 })]);

    GameSpawnStart::of_spawn("camp", spawn, &read(placements), is_saved)
  };
  let medkit = |name: &str, story_id: &str| {
    format!("[placement.zaton.{name}]\nentity = medkit\nposition = 0, 0, 0\nstory_id = {story_id}\n")
  };

  assert_eq!(
    start(&medkit("medkit", "supplies"), false)
      .expect("started")
      .spawn
      .placements
      .len(),
    2
  );

  for (name, story_id, told) in [
    ("actor", "supplies", "share the key 'zaton.actor'"),
    ("medkit", "hero", "story id 'hero'"),
  ] {
    let placements: String = medkit(name, story_id);
    let error: String = start(&placements, false).err().expect("refused").to_string();

    assert!(
      error.contains(&format!("[placement.zaton.{name}] is refused")),
      "{error}"
    );
    assert!(error.contains(told), "{error}");
    assert_eq!(start(&placements, true).expect("opened").spawn.placements.len(), 1);
  }
}

#[test]
fn reports_the_placements_that_do_not_read() {
  let issues: Vec<String> = list_issues(&format!(
    "{RIFLE_DEFINITIONS}{RIFLE_HUD}{}",
    "\
[entity.addon]
item = addon

[item.addon]
type = weapon_addon
weight = 1
cost = 1

[weapon.wpn_ak74.addons.silencer.fits.1]
item = addon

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

[placement.zaton.smart]
entity = smart_terrain
position = 0, 0, 0
volume.shapes.1.radius = 1

[placement.zaton.nothing]
entity = space_restrictor
position = 0, 0, 0

[placement.zaton.gear]
entity = medkit
position = 0, 0, 0
item = { rounds = 5, addons = [scope] }
visual = .ogf
custom_data = \"[story_object]\", \"story_id = gear\"

[placement.zaton.rifle]
entity = wpn_ak74
position = 0, 0, 0
item = { rounds = 31, addons = [silencer, scope] }
ladder.size = 1, 4, 0

[placement.zaton.launcher]
entity = launcher
position = 0, 0, 0
item.rounds = 1

[placement.zaton.zone]
entity = space_restrictor
position = 0, 0, 0
item.condition = 0.5
custom_data = \"[logic\"
switching = group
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
    "'wolf' is a creature, and only a spawn places one",
    "'smart_terrain' is a smart terrain, and only a spawn places one",
    "places no item, box of items, model, ladder or volume, so its object does nothing",
    "[placement.zaton.gear] item.rounds: is for a weapon or ammo, which 'medkit' is not",
    "[placement.zaton.gear] item.addons: has a 'scope', which 'medkit' does not take",
    "[placement.zaton.rifle] item.rounds: is 31, and 'wpn_ak74' holds 30",
    "[placement.zaton.rifle] item.addons: has a 'scope', which 'wpn_ak74' does not take",
    "[placement.zaton.rifle] ladder: is on 'wpn_ak74', an item, which could be taken away",
    "[placement.zaton.zone] ladder.size: needs two sides above 0",
    "[placement.zaton.zone] switching: is for a squad",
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

  assert_eq!(issues.len(), 20, "{issues:#?}");
}
