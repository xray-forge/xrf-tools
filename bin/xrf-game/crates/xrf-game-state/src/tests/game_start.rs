//! A new game started from configs given as text and a spawn built in memory, with no tree on disk: the game a tree's
//! opening opens from the same configs and spawn.

use std::sync::Arc;
use std::time::Duration;

use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_game_config::ConfigIssues;
use xrf_game_movement::{MovementCamera, MovementMode, Mover};
use xrf_gamemtl::GameMtlFile;
use xrf_job::testing::create_test_pool;
use xrf_math::glam::Vec3;
use xrf_physics::PhysicsWorld;

use crate::fixtures::fixture_digests::assert_pinned;
use crate::fixtures::fixture_starts::{OPENED, OPENED_FIELDS, SEED, SPAWN_GUID, START, SYSTEM, spawn_start};
use crate::fixtures::fixture_states::fixture_visuals;
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_start::GameStart;
use crate::spawn::game_start_characters::GameStartCharacters;
use crate::spawn::game_start_parts::GameStartParts;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_rules::GameRules;
use crate::state::game_state::GameState;
use crate::state::game_state_parts::GameStateParts;
use crate::state::level::game_level_map::GameLevelMap;

#[test]
fn starts_a_game_from_text_configs_and_a_spawn_in_memory_at_the_pinned_digest() {
  let configs: Arc<TextConfigSource> = Arc::new(TextConfigSource::new(SYSTEM, &[]));
  let start: GameStart = GameStart::read(GameStartParts {
    spawn: spawn_start(SPAWN_GUID),
    configs: &*configs,
    characters: GameStartCharacters {
      characters: Characters::default(),
      issues: ConfigIssues::default(),
      elapsed: Duration::ZERO,
    },
    engine: XrayEngine::default(),
    seed: SEED,
  })
  .expect("the start reads");
  let state: GameState = GameState::of_start(
    start,
    GameStateParts {
      seed: SEED,
      rules: GameRules::default(),
      mover: Mover::new(MovementCamera::looking_at(START, START + Vec3::Z), MovementMode::Walk),
      configs,
      materials: &GameMtlFile::new(Vec::new(), Vec::new()),
      visuals: fixture_visuals(),
      physics: PhysicsWorld::new().expect("a world"),
      map: GameLevelMap {
        grid: None,
        identity: 0,
      },
      pool: &Arc::new(create_test_pool(1)),
    },
  )
  .expect("the game starts");

  assert_pinned(&GameStateDigests::of(0, &state), "OPENED", OPENED, OPENED_FIELDS);
}
