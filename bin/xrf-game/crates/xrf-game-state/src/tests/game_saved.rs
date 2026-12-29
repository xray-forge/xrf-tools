//! Saves of a running game load back in place between ticks.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_contract::{Difficulty, MovementAction, MovementInputKind};
use xrf_game_graph::{GraphVertex, LevelId, WorldGraphBuilder};
use xrf_game_loop::{LoopOutcome, LoopState, LoopStepper};
use xrf_game_movement::{MovementInput, WalkStance};
use xrf_game_objects::{ObjectId, ObjectRecord};
use xrf_game_serialization::{StateEncoder, StateKeys, StateReadNote, StateSerialize, StateWriter};
use xrf_math::glam::Vec3;

use crate::fixtures::fixture_states::{
  LEVEL, NEXT_LEVEL, next_level, patrol_state, player_control, player_id, record, squad_state, state, static_data_mut,
  travel_state, walking_state, world_command,
};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_rules::GameRules;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

fn hold(action: MovementAction, is_pressed: bool) -> GameCommand {
  player_control(GameControl::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

fn run(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

#[test]
fn writes_the_parts_it_copies_as_the_state_writes_them() {
  for game in [squad_state(), patrol_state(), walking_state()] {
    let keys: StateKeys<'_> = game.static_data.get_state_keys();
    let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

    game.write_saved(&mut encoder);

    let saved: GameSaved = game.take_saved();

    assert_eq!(saved.encode(&keys).expect("a save"), encoder.finish().expect("a save"));
    assert_eq!(GameStateDigest::of_saved(7, &saved), GameStateDigest::of(7, &game));
  }
}

/// Saved crouching on the move; after the load, the game reaches the same state as before it, bit for bit.
#[test]
fn loads_a_save_in_place_back_to_the_digest_it_was_saved_at() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), walking_state());

  stepper
    .step([hold(MovementAction::Forward, true), hold(MovementAction::Down, true)])
    .expect("a step");
  run(&mut stepper, 30);

  let tick: u64 = stepper.get_time().tick;
  let digest: GameStateDigest = GameStateDigest::of(tick, stepper.get_state());
  let body: Vec<u8> = {
    let state: &GameState = stepper.get_state();

    state
      .take_saved()
      .encode(&state.static_data.get_state_keys())
      .expect("a save")
  };

  stepper.step([hold(MovementAction::Down, false)]).expect("a step");
  run(&mut stepper, 40);

  let walked_on: GameStateDigest = GameStateDigest::of(stepper.get_time().tick, stepper.get_state());

  assert_ne!(
    GameStateDigest::of(tick, stepper.get_state()),
    digest,
    "the walk moved on"
  );

  stepper
    .restore(tick, |state: &mut GameState| {
      let (saved, notes): (GameSaved, Vec<StateReadNote>) = state.read_saved(&body)?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");

  let state: &GameState = stepper.get_state();
  let walk = state.get_player_body().expect("the player's body").get_walk();
  let character = walk.character.get().expect("a controller made again");

  assert_eq!(stepper.get_time().tick, tick);
  assert_eq!(GameStateDigest::of(tick, state), digest);
  assert_eq!(walk.stance, WalkStance::Crouching);
  assert!(state.level.physics.get_character(character).is_ok());

  stepper.step([hold(MovementAction::Down, false)]).expect("a step");
  run(&mut stepper, 40);

  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    walked_on
  );
}

#[test]
fn loads_the_rules_a_game_was_saved_with() {
  let mut game: GameState = squad_state();

  game.rules.difficulty = Difficulty::Veteran;

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let body: Vec<u8> = game.take_saved().encode(&keys).expect("a save");
  let mut loading: GameState = squad_state();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loading.read_saved(&body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  loading.load_saved(saved).expect("loaded");

  assert_eq!(loading.rules.difficulty, Difficulty::Veteran);
  assert_eq!(GameStateDigest::of(0, &loading), GameStateDigest::of(0, &game));
}

#[test]
fn keeps_through_a_save_the_difficulty_a_world_command_sets_moving_only_its_field() {
  let base: GameStateDigests = GameStateDigests::of(0, &squad_state());
  let mut game: GameState = squad_state();

  assert!(matches!(
    game.apply(world_command(GameWorldCommand::SetDifficulty(Difficulty::Veteran))),
    LoopOutcome::Taken
  ));

  let moved: GameStateDigests = GameStateDigests::of(0, &game);

  assert_eq!(game.rules.difficulty, Difficulty::Veteran);
  assert_ne!(moved.whole, base.whole);
  assert_eq!(moved.fields.find_differences(&base.fields), ["rules.difficulty"]);

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let body: Vec<u8> = game.take_saved().encode(&keys).expect("a save");
  let mut loading: GameState = squad_state();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loading.read_saved(&body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  loading.load_saved(saved).expect("loaded");

  assert_eq!(loading.rules.difficulty, Difficulty::Veteran);
  assert_eq!(GameStateDigests::of(0, &loading).whole, moved.whole);
}

/// Such a save was written before the game kept its rules.
#[test]
fn reads_a_save_without_rules_at_the_stalkers_difficulty_noting_the_default() {
  let mut game: GameState = squad_state();

  game.rules.difficulty = Difficulty::Master;

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  encoder.begin_struct();
  encoder.write_field("world");
  game.world.write(&mut encoder);
  encoder.write_field("progress");
  game.progress.write(&mut encoder);
  encoder.write_field("level");
  encoder.begin_struct();
  encoder.write_field("graph_level");
  game.level.graph_level.write(&mut encoder);
  encoder.write_field("entered");
  game.level.entered.write(&mut encoder);
  encoder.end_struct();
  encoder.end_struct();

  let body: Vec<u8> = encoder.finish().expect("a save");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body).expect("a body");

  assert_eq!(saved.rules, GameRules::default());
  assert_eq!(saved.rules.difficulty, Difficulty::Stalker);
  assert_eq!(
    notes,
    [StateReadNote::Defaulted {
      owner: "GameSaved",
      field: String::from("rules")
    }]
  );
}

/// The levels come in another order and the vertices with them, as after an edit of the world.
#[test]
fn reads_a_save_by_the_names_of_its_levels_into_a_graph_that_numbers_them_otherwise() {
  let game: GameState = travel_state();
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut builder: WorldGraphBuilder = WorldGraphBuilder::default();

  for (name, x) in [("hilltop", 1000.0), ("shore", 0.0)] {
    let level: LevelId = builder.add_level(name);

    builder.add_vertex(GraphVertex {
      level,
      level_point: Vec3::ZERO,
      game_point: Vec3::new(x, 0.0, 0.0),
      kind: [0; 4],
    });
  }

  let mut other: GameState = state();

  static_data_mut(&mut other).graph = Arc::new(builder.build().expect("a graph"));

  let (saved, notes): (GameSaved, Vec<StateReadNote>) = other.read_saved(&body).expect("a body");
  let shore: LevelId = LevelId::new(1, "shore");

  assert!(notes.is_empty(), "{notes:?}");
  assert_eq!(saved.level.graph_level, Some(shore));
  assert_eq!(saved.world.objects.get_level(player_id()), Some(shore));
  assert_eq!(
    saved.world.objects.count_on_level(shore),
    game.world.objects.count_on_level(*LEVEL)
  );
}

#[test]
fn releases_a_loaded_object_of_the_level_when_the_level_is_left() {
  let mut game: GameState = travel_state();
  let stairs: ObjectId = game
    .world
    .objects
    .create(
      ObjectRecord {
        is_level_scoped: true,
        ..record(String::from("stairs"), "stairs", Vec3::ZERO)
      },
      Some(*LEVEL),
    )
    .expect("created");
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = game.read_saved(&body).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  game.load_saved(saved).expect("loaded");
  assert!(game.world.objects.get_records().get(stairs).is_some());

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  stepper
    .step([world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
      Some(*NEXT_LEVEL),
      None,
    ))))])
    .expect("a step");

  assert!(stepper.get_state().world.objects.get_records().get(stairs).is_none());
}

#[test]
fn refuses_in_place_a_save_of_another_level() {
  let mut game: GameState = walking_state();
  let mut saved: GameSaved = game.take_saved();
  let before: GameStateDigest = GameStateDigest::of(0, &game);

  saved.level.graph_level = Some(*NEXT_LEVEL);

  assert!(game.load_saved(saved).is_err());
  assert_eq!(GameStateDigest::of(0, &game), before);
}
