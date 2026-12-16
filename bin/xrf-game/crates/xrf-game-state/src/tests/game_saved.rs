//! Saves the parts of a running game a save keeps and loads them back in place, between ticks.

use std::time::Duration;

use xrf_game_archive::{Archived, StateEncoder, StateKeys, StateReadNote, StateWriter};
use xrf_game_contract::{Difficulty, MovementAction, MovementInputKind};
use xrf_game_loop::{LoopOutcome, LoopState, LoopStepper};
use xrf_game_movement::{MovementInput, WalkStance};
use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SavePlayer};

use crate::fixtures::fixture_states::{patrol_state, player_control, save_context, squad_state, walking_state};
use crate::save::game_save_context::GameSaveContext;
use crate::save::game_save_load::GameSaveLoad;
use crate::save::game_save_proof::GameSaveProof;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::digest::game_state_digests::GameStateDigests;
use crate::state::game_command::GameCommand;
use crate::state::game_control::GameControl;
use crate::state::game_rules::GameRules;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

/// Holds or lets go `action` from the next tick.
fn hold(action: MovementAction, is_pressed: bool) -> GameCommand {
  player_control(GameControl::Input(MovementInput {
    at: Duration::ZERO,
    kind: MovementInputKind::Action { action, is_pressed },
  }))
}

/// Steps `stepper` `ticks` times with nothing sent.
fn run(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

/// The copy a save takes writes the save the state writes, and digests as the state does.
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

/// A walker saved crouching on the move, then walked on, loads back in place at the tick it was saved at: the state
/// digests as saved, the walk holds a controller in the level's physics again in its crouch, and the game steps on to
/// the state the walk reached before the load, bit for bit.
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
      let keys: StateKeys<'_> = state.static_data.get_state_keys();
      let (saved, notes): (GameSaved, Vec<StateReadNote>) =
        GameSaved::decode(&body, &keys, state.caches.hit_boxes_mut())?;

      assert!(notes.is_empty(), "{notes:?}");

      state.load_saved(saved)
    })
    .expect("loaded");

  let state: &GameState = stepper.get_state();
  let walk = state.get_player_mover().expect("the player's mover").get_walk();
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

/// The rules a game was saved with come back with its load into a game played by others, digesting as saved.
#[test]
fn loads_the_rules_a_game_was_saved_with() {
  let mut game: GameState = squad_state();

  game.rules.difficulty = Difficulty::Veteran;

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let body: Vec<u8> = game.take_saved().encode(&keys).expect("a save");
  let mut loading: GameState = squad_state();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) =
    GameSaved::decode(&body, &keys, loading.caches.hit_boxes_mut()).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  loading.load_saved(saved).expect("loaded");

  assert_eq!(loading.rules.difficulty, Difficulty::Veteran);
  assert_eq!(GameStateDigest::of(0, &loading), GameStateDigest::of(0, &game));
}

/// A difficulty its world command sets in play moves the digest in the rules' field alone, and a save keeps it: the
/// game loaded from the save plays at that difficulty, digesting as saved.
#[test]
fn keeps_through_a_save_the_difficulty_a_world_command_sets_moving_only_its_field() {
  let base: GameStateDigests = GameStateDigests::of(0, &squad_state());
  let mut game: GameState = squad_state();

  assert!(matches!(
    game.apply(GameCommand::World(GameWorldCommand::SetDifficulty(Difficulty::Veteran))),
    LoopOutcome::Taken
  ));

  let moved: GameStateDigests = GameStateDigests::of(0, &game);

  assert_eq!(game.rules.difficulty, Difficulty::Veteran);
  assert_ne!(moved.whole, base.whole);
  assert_eq!(moved.fields.find_differences(&base.fields), ["rules.difficulty"]);

  let keys: StateKeys<'_> = game.static_data.get_state_keys();
  let body: Vec<u8> = game.take_saved().encode(&keys).expect("a save");
  let mut loading: GameState = squad_state();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) =
    GameSaved::decode(&body, &keys, loading.caches.hit_boxes_mut()).expect("a body");

  assert!(notes.is_empty(), "{notes:?}");

  loading.load_saved(saved).expect("loaded");

  assert_eq!(loading.rules.difficulty, Difficulty::Veteran);
  assert_eq!(GameStateDigests::of(0, &loading).whole, moved.whole);
}

/// A save written before the game kept its rules, holding every other part, reads tolerantly as a game played by the
/// default rules, at the stalker's difficulty, with a note that says so.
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
  let (saved, notes): (GameSaved, Vec<StateReadNote>) =
    GameSaved::decode(&body, &keys, game.caches.hit_boxes_mut()).expect("a body");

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

/// A save standing on another level of the game graph is refused in place, the state left as it was.
#[test]
fn refuses_in_place_a_save_of_another_level() {
  let mut game: GameState = walking_state();
  let mut saved: GameSaved = game.take_saved();
  let before: GameStateDigest = GameStateDigest::of(0, &game);

  saved.level.graph_level = Some(saved.level.graph_level.map_or(1, |level| level.wrapping_add(1)));

  assert!(game.load_saved(saved).is_err());
  assert_eq!(GameStateDigest::of(0, &game), before);
}

/// A save's body loads through the proof a load runs: read with the game's key tables and hitbox sets, compared with
/// the game's origin and digested, then put in place. The digest reads back as recorded, proven or, from a build with
/// uncommitted changes, kept; a body the header does not digest to parts.
#[test]
fn loads_a_body_through_its_proof_back_to_the_digest_its_header_recorded() {
  let mut game: GameState = squad_state();
  let context: GameSaveContext = save_context(&game.static_data);
  let saved: GameSaved = game.take_saved();
  let body: Vec<u8> = saved.encode(&context.get_keys()).expect("a save");
  let header = |digest: u64| SaveHeader {
    name: String::from("Proof"),
    origin: context.create_origin(SaveLevel {
      name: game.level.name.clone(),
      identity: game.level.identity,
    }),
    moment: SaveMoment {
      tick: 40,
      game_ms: 0,
      time_of_day_s: 0.0,
      written_unix_ms: 0,
    },
    player: SavePlayer {
      name: String::new(),
      health: 1.0,
    },
    seed: 0,
    parts: Vec::new(),
    migrations: Vec::new(),
    digest,
  };
  let recorded: SaveHeader = header(GameStateDigest::of_saved(40, &saved).get_value());
  let other: SaveHeader = header(1);
  let load: GameSaveLoad = GameSaveLoad::apply(&mut game, &recorded, &body, &context).expect("loaded");

  assert!(load.differences.is_empty(), "{:?}", load.differences);
  assert!(load.notes.is_empty(), "{:?}", load.notes);
  assert_ne!(load.proof, GameSaveProof::Parted);
  assert_eq!(GameStateDigest::of(40, &game), GameStateDigest::of_saved(40, &saved));

  match GameSaveLoad::apply(&mut game, &other, &body, &context) {
    Ok(load) => assert_eq!(load.proof, GameSaveProof::Parted),
    Err(error) => assert!(error.to_string().contains("did not read back whole"), "{error}"),
  }
}
