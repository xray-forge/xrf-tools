//! A new game started from configs given as text and a spawn built in memory, with no tree on disk: the game a tree's
//! opening opens from the same configs and spawn. It opens with how far every sound it may make carries read.

use std::sync::Arc;
use std::time::Duration;

use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_game_config::{ConfigFile, ConfigIssues};
use xrf_game_inventory::{ItemDefinition, ItemDefinitions, ItemUsage, ItemUses};
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_sound::fixtures::fixture_sound_ranges::FixtureSoundRanges;
use xrf_gamemtl::GameMtlFile;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;
use xrf_spawn::ClsId;

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::fixture_digests::assert_pinned;
use crate::fixtures::fixture_starts::{OPENED, OPENED_FIELDS, SEED, SPAWN_GUID, START, SYSTEM, spawn_start};
use crate::fixtures::fixture_states::fixture_visuals;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::fixtures::weapon_definition_fixtures::read_weapon_definitions;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::game_start::GameStart;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_state_parts::GameStateParts;
use crate::state::level::game_level_map::GameLevelMap;

/// Starts the test spawn's game from `system` and `definitions`, its sounds read through `sounds`.
fn start(system: &str, definitions: &GameDefinitions, sounds: Arc<FixtureSoundRanges>) -> GameState {
  let configs: Arc<TextConfigSource> = Arc::new(TextConfigSource::new(system, &[]));
  let start: GameStart = GameStart::read(GameStartParts {
    spawn: spawn_start(SPAWN_GUID),
    configs: &*configs,
    definitions,
    characters: GameStartCharacters {
      characters: Characters::default(),
      issues: ConfigIssues::default(),
      elapsed: Duration::ZERO,
    },
    engine: XrayEngine::default(),
    seed: SEED,
  })
  .expect("the start reads");

  GameState::of_start(
    start,
    GameStateParts {
      seed: SEED,
      rules: GameRules::default(),
      camera: MovementCamera::looking_at(START, START + Vec3::Z),
      mode: MovementMode::Walk,
      configs,
      materials: &GameMtlFile::new(Vec::new(), Vec::new()),
      sounds,
      visuals: fixture_visuals(),
      physics: PhysicsWorld::new().expect("a world"),
      map: GameLevelMap {
        grid: None,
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
fn opens_with_how_far_each_sound_its_configs_name_carries_read() {
  let sounds: Arc<FixtureSoundRanges> = Arc::new(FixtureSoundRanges::new([("shot", 90.0), ("eat", 10.0)]));
  let bread: ItemDefinition = ItemDefinition {
    usage: Some(ItemUsage {
      uses: ItemUses::Limited(1),
      is_removed_when_spent: true,
      sound: Some(String::from("eat")),
      effects: Vec::new(),
    }),
    ..ItemDefinition::new(ClsId::SFood)
  };
  let system: &str = "[wpn_ak74]\n";
  let rifle: String = RIFLE_DEFINITIONS.replace(
    "sounds.shot.1.files = weapons\\ak74_shot",
    "sounds.shot.1.files = shot\nsounds.empty_click.1.files = missing",
  );
  let mut state: GameState = start(
    system,
    &GameDefinitions {
      items: Arc::new(ItemDefinitions::new([(String::from("bread"), bread)])),
      weapons: Arc::new(read_weapon_definitions(
        &ConfigFile::parse("system.ltx", system).expect("parsed"),
        &format!("{rifle}{RIFLE_HUD}"),
      )),
      ..GameDefinitions::default()
    },
    Arc::clone(&sounds),
  );

  assert_eq!(sounds.count_reads(), 3);
  assert_eq!(state.caches.sound_ranges_mut().find_or_read("shot"), Ok(90.0));
  assert_eq!(state.caches.sound_ranges_mut().find_or_read("eat"), Ok(10.0));
  assert!(state.caches.sound_ranges_mut().find_or_read("missing").is_err());
  assert_eq!(sounds.count_reads(), 3, "nothing read again once needed");
}
