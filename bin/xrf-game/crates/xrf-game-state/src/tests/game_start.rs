//! A new game starts from text configs and an in-memory spawn, without a tree on disk.

use std::sync::Arc;
use std::time::Duration;

use xray_gamemtl::GameMtlFile;
use xrf_character::Characters;
use xrf_collections::BTreeMap;
use xrf_engine_target::XrayEngine;
use xrf_error::XrfResult;
use xrf_game_attributes::AttributeRegistry;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_contract::fixtures::sound_fixtures::sound;
use xrf_game_contract::{ItemType, SoundReference};
use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_graph::GraphLevel;
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemUsage, ItemUses, LoadoutChoice, LoadoutItem};
use xrf_game_movement::{MovementCamera, MovementMode, WalkStance};
use xrf_game_objects::{
  EntityName, ObjectCreature, ObjectId, ObjectPlace, ObjectRecord, ObjectRegistry, PlacementKey, TeleportCause,
};
use xrf_game_simulation::CharacterPart;
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::definition_fixtures::{read_definitions, read_level_contents};
use crate::fixtures::fixture_digests::assert_pinned;
use crate::fixtures::fixture_starts::{OPENED, OPENED_FIELDS, SEED, START, SYSTEM, world_start};
use crate::fixtures::fixture_states::{fixture_visuals, record};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_start::GameStart;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::spawn::game_world_start::GameWorldStart;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_state_parts::GameStateParts;
use crate::state::level::game_level_map::GameLevelMap;

/// A player who starts with the loadout `poor`, and a loadout that a new game may choose.
const LOADOUTS: &str = "\
[entity.bread]
item = bread

[entity.actor]
creature = actor
inventory = actor
loadout = poor

[item.bread]
type = consumable
weight = 0.3
cost = 1

[creature_inventory.actor]
max_weight = 50

[loadout.poor]
money = 20
items.bread.item = bread

[loadout.rich]
money = 2500
items.bread = { item = bread, count = 3 }

[creature.actor]
type = actor
";

fn read_start(
  world: GameWorldStart,
  configs: &TextConfigSource,
  definitions: &GameDefinitions,
  loadout: Option<LoadoutChoice>,
) -> XrfResult<GameStart> {
  GameStart::read(GameStartParts {
    world,
    configs,
    definitions: Arc::new(definitions.clone()),
    characters: GameStartCharacters {
      characters: Characters::default(),
      issues: ConfigIssues::default(),
      elapsed: Duration::ZERO,
    },
    engine: XrayEngine::default(),
    seed: SEED,
    loadout,
    facts: BTreeMap::new(),
  })
}

fn start(system: &str, definitions: &GameDefinitions, sounds: Arc<FixtureSoundRanges>) -> GameState {
  let configs: Arc<TextConfigSource> = Arc::new(TextConfigSource::new(system, &[]));
  let start: GameStart = read_start(world_start(), &configs, definitions, None).expect("the start reads");

  open(start, configs, sounds)
}

fn open(start: GameStart, configs: Arc<TextConfigSource>, sounds: Arc<FixtureSoundRanges>) -> GameState {
  GameState::of_start(
    start,
    GameStateParts {
      seed: SEED,
      rules: GameRules::default(),
      mode: MovementMode::Walk,
      configs,
      materials: &GameMtlFile::new(Vec::new(), Vec::new()),
      sounds,
      visuals: fixture_visuals(),
      physics: PhysicsWorld::new().expect("a world"),
      map: GameLevelMap {
        mesh: None,
        identity: 0,
      },
      pool: &Arc::new(create_test_pool(1)),
    },
  )
  .expect("the game starts")
}

#[test]
fn starts_a_game_from_text_configs_and_a_spawn_in_memory_at_the_pinned_digest() {
  let state: GameState = start(SYSTEM, &GameDefinitions::default(), Arc::default());

  assert_pinned(&GameStateDigests::of(0, &state), "OPENED", OPENED, OPENED_FIELDS);
}

#[test]
fn stands_the_player_where_it_is_placed_facing_as_placed() {
  let configs: Arc<TextConfigSource> = Arc::new(TextConfigSource::new(SYSTEM, &[]));
  let mut world: GameWorldStart = world_start();
  let placed: ObjectPlace = ObjectPlace {
    direction: Vec3::new(0.25, 0.5, 0.25),
    ..world.objects.get_place(world.player).expect("the actor's place")
  };

  world.objects.teleport_to(world.player, placed, TeleportCause::Spawn);

  let state: GameState = open(
    read_start(world, &configs, &GameDefinitions::default(), None).expect("the start reads"),
    configs,
    Arc::default(),
  );
  let camera: MovementCamera = *state.get_player_body().expect("the player's body").get_camera();
  let eye: f32 = state
    .static_data
    .movement
    .modes
    .walk
    .get_eye_height(WalkStance::Standing);

  assert_eq!(state.world.objects.get_place(state.world.player), Some(placed));
  assert_eq!(camera.position, START + Vec3::Y * eye);
  // Level: the placement's pitch and bank are the model's.
  assert_eq!(
    state.get_player_heading(),
    camera.get_heading(),
    "the look and the intent agree"
  );
  assert!((camera.get_heading().yaw + 0.5).abs() < 1.0e-5 && camera.get_heading().pitch.abs() < 1.0e-5);
}

#[test]
fn keeps_what_the_level_of_the_actor_contains_and_not_the_others() {
  let mut world: GameWorldStart = world_start();
  let read_contents = |level: &GraphLevel| {
    let text: String = format!(
      "[patrol.{0}.walk_{0}]\npoints.1.position = 0, 0, 0\n[placement.{0}.stairs]\nentity = stairs\nposition = 0, 0, \
       0\nladder.size = 1, 4, 0.5\ncustom_data = \"[logic]\"\n",
      level.name
    );

    read_level_contents(&text, &level.name, &GameDefinitions::default()).0
  };

  world.contents = world
    .graph
    .get_levels()
    .iter()
    .map(|level| (level.id, read_contents(level)))
    .collect();

  let key: PlacementKey = PlacementKey::new(Some(&world.level.name), "stairs").expect("a key");

  world.level_placed = world.contents[&world.level.id].place(&world.graph);

  let level: String = world.level.name.clone();
  let configs: TextConfigSource = TextConfigSource::new(SYSTEM, &[]);
  let mut start: GameStart = read_start(world, &configs, &GameDefinitions::default(), None).expect("the start reads");
  let patrols: Vec<&str> = start.contents.patrols.iter().map(|(name, _)| name).collect();

  assert_eq!(patrols, [format!("walk_{level}")]);
  assert!(start.custom_data.get_placed(&key).is_some());
}

#[test]
fn opens_with_how_far_each_sound_its_configs_name_carries_read() {
  let sounds: Arc<FixtureSoundRanges> = Arc::new(FixtureSoundRanges::new([("shot", 90.0), ("eat", 10.0)]));
  let bread: ItemDefinition = ItemDefinition {
    usage: Some(ItemUsage {
      uses: ItemUses::Limited(1),
      is_removed_when_spent: true,
      sound: sound("eat"),
      effects: Vec::new(),
    }),
    ..ItemDefinition::new(ItemType::Consumable)
  };
  let system: &str = "[wpn_ak74]\n";
  let rifle: String = RIFLE_DEFINITIONS.replace(
    "sounds.shot = ak74_shot",
    "sounds.shot = shot\nsounds.empty_click = missing",
  );
  let mut state: GameState = start(
    system,
    &GameDefinitions {
      items: Arc::new(ItemDefinitions::new(
        [(EntityName::new("bread"), bread)],
        &AttributeRegistry::default(),
      )),
      weapons: read_weapon_definitions(
        &ConfigFile::parse("system.ltx", system).expect("parsed"),
        &format!("{rifle}{RIFLE_HUD}"),
      ),
      ..GameDefinitions::default()
    },
    Arc::clone(&sounds),
  );

  let named = |name: &str| SoundReference::Definition(String::from(name));

  assert_eq!(sounds.count_reads(), 3);
  assert_eq!(state.caches.sound_ranges_mut().find_or_read(&named("shot")), Ok(90.0));
  assert_eq!(state.caches.sound_ranges_mut().find_or_read(&named("eat")), Ok(10.0));
  assert!(state.caches.sound_ranges_mut().find_or_read(&named("missing")).is_err());
  assert_eq!(sounds.count_reads(), 3, "nothing read again once needed");
}

#[test]
fn starts_the_player_with_its_own_loadout_or_the_one_a_new_game_chooses() {
  let configs: TextConfigSource = TextConfigSource::new(SYSTEM, &[]);
  let definitions: GameDefinitions = read_definitions(LOADOUTS);
  let count = |loadout: Option<LoadoutChoice>| -> Result<(usize, u32), String> {
    read_start(world_start(), &configs, &definitions, loadout)
      .map(|start| {
        (
          start.objects.get_children(start.player).len(),
          start.inventory_stores.money.get(start.player),
        )
      })
      .map_err(|error| error.to_string())
  };
  let (bare, none): (usize, u32) = count(Some(LoadoutChoice::Items(Vec::new()))).expect("the start reads");

  assert_eq!(none, 0, "a list of items brings no money");
  assert_eq!(count(None), Ok((bare + 1, 20)));
  assert_eq!(
    count(Some(LoadoutChoice::Named(String::from("rich")))),
    Ok((bare + 3, 2500))
  );
  assert_eq!(
    count(Some(LoadoutChoice::Items(vec![LoadoutItem {
      entity: EntityName::new("bread"),
      count: 5,
    }]))),
    Ok((bare + 5, 0))
  );

  let refusal: String = count(Some(LoadoutChoice::Named(String::from("lost")))).expect_err("no such loadout");

  assert!(
    refusal.contains("the player cannot start with the loadout 'lost': no definition declares the loadout"),
    "{refusal}"
  );
}

#[test]
fn fills_a_box_with_the_loadout_of_its_entity() {
  let definitions: GameDefinitions = read_definitions(&format!(
    "{LOADOUTS}
[entity.crate]
inventory = crate
loadout = rich

[entity.empty_crate]
inventory = crate

[creature_inventory.crate]
max_weight = 100
"
  ));
  let mut world: GameWorldStart = world_start();
  let mut place = |entity: &str| -> ObjectId {
    world
      .objects
      .create(record(String::from(entity), entity, START), Some(world.level.id))
      .expect("a box")
  };
  let [filled, empty]: [ObjectId; 2] = ["crate", "empty_crate"].map(&mut place);
  let start: GameStart =
    read_start(world, &TextConfigSource::new(SYSTEM, &[]), &definitions, None).expect("the start reads");

  assert_eq!(start.objects.get_children(filled).len(), 3);
  assert!(start.objects.get_children(empty).is_empty());
}

#[test]
fn gives_the_player_the_faction_of_its_placement_only_as_the_actor_placed() {
  let definitions: GameDefinitions = read_definitions(&format!(
    "{LOADOUTS}
[entity.bandit]
creature = actor
inventory = actor
faction = bandit

[relation_scale.faction]
levels.neutral.attitude = neutral

[faction.bandit]

[faction.loner]
"
  ));
  let configs: TextConfigSource = TextConfigSource::new(&format!("{SYSTEM}\n[bandit]\n"), &[]);

  for (actor, faction) in [("actor", "loner"), ("bandit", "bandit")] {
    let mut world: GameWorldStart = world_start();
    let key: PlacementKey = PlacementKey::new(Some("shore"), "actor").expect("a key");

    world.objects = ObjectRegistry::default();
    world.player = world
      .objects
      .create(
        ObjectRecord {
          placement: Some(key.clone()),
          ..record(String::from("actor"), "actor", START)
        },
        Some(world.level.id),
      )
      .expect("the actor's record");
    assert!(world.objects.set_creature(world.player, ObjectCreature { health: 1.0 }));
    world.placed.parts.characters.insert(
      key,
      CharacterPart {
        faction: Some(DefinitionReference::parse("loner").expect("a name")),
        ..CharacterPart::default()
      },
    );
    world
      .set_actor(&EntityName::new(actor), &definitions, &configs)
      .expect("the actor plays");

    let start: GameStart = read_start(world, &configs, &definitions, None).expect("the start reads");

    assert_eq!(
      start.factions.get(start.player).copied(),
      definitions.relations.factions.find(faction),
      "{actor}"
    );
  }
}

#[test]
fn starts_the_player_in_the_faction_of_its_entity() {
  let definitions: GameDefinitions = read_definitions(&format!(
    "{LOADOUTS}\n![entity.actor]\nfaction = loner\n\n[relation_scale.faction]\nlevels.neutral.attitude = neutral\n\n\
     [faction.loner]\n"
  ));
  let mut world: GameWorldStart = world_start();

  // A placed actor is a creature.
  assert!(world.objects.set_creature(world.player, ObjectCreature { health: 1.0 }));

  let start: GameStart =
    read_start(world, &TextConfigSource::new(SYSTEM, &[]), &definitions, None).expect("the start reads");

  assert_eq!(
    start.factions.get(start.player).copied(),
    definitions.relations.factions.find("loner")
  );
}
