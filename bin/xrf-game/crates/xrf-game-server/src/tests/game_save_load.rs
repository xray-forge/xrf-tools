//! A save's body loaded in place of the game's state through the proof of its digest, or refused with the game as it
//! was.

use xrf_error::XrfError;
use xrf_game_loop::LoopStepper;
use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SaveName, SavePlayer};
use xrf_game_state::fixtures::fixture_states::{STEP, squad_state};
use xrf_game_state::{GameSaved, GameState, GameStateDigest};

use crate::fixtures::fixture_saves::save_context;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::file::game_save_proof::GameSaveProof;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;

/// A save's body loads through the proof a load runs: read with the game's key tables and body models, compared with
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

/// A body that does not read, one that reads back to another digest than its game would prove, and one of another level
/// of the game graph are each refused with the running game as it was: its state, what its caches hold, and where it
/// steps on to.
#[test]
fn refuses_a_body_leaving_the_running_game_and_its_caches_as_they_were() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(STEP, squad_state());
  let mut untouched: LoopStepper<GameState> = LoopStepper::new(STEP, squad_state());

  stepper.step([]).expect("a step");
  untouched.step([]).expect("a step");

  let tick: u64 = stepper.get_time().tick;
  let context: GameSaveContext = save_context(&stepper.get_state().static_data);
  let snapshot: GameSaveSnapshot = GameSaveSnapshot::take(&stepper);
  let name: SaveName = SaveName::new("Refused").expect("a name");
  let header: SaveHeader = snapshot.create_header(&context, &name, 0);
  let body: Vec<u8> = snapshot.saved.encode(&context.get_keys()).expect("a save");
  let mut misread: SaveHeader = header.clone();
  let mut elsewhere: GameSaveSnapshot = snapshot;

  misread.digest ^= 1;
  elsewhere.saved.level.graph_level = Some(elsewhere.saved.level.graph_level.map_or(1, |level| level + 1));

  let elsewhere_header: SaveHeader = elsewhere.create_header(&context, &name, 0);
  let elsewhere_body: Vec<u8> = elsewhere.saved.encode(&context.get_keys()).expect("a save");
  let digest: GameStateDigest = GameStateDigest::of(tick, stepper.get_state());
  let caches: String = format!("{:?}", stepper.get_state().caches);

  for (header, body, reason) in [
    (&header, &body[..body.len() / 2], ""),
    (&misread, &body[..], "did not read back whole"),
    (
      &elsewhere_header,
      &elsewhere_body[..],
      "it loads only by opening its level",
    ),
  ] {
    stepper
      .restore(tick, |state: &mut GameState| {
        let error: XrfError = GameSaveLoad::apply(state, header, body, &context).expect_err("refused");

        assert!(error.to_string().contains(reason), "{error}");
        assert_eq!(GameStateDigest::of(tick, state), digest);
        assert_eq!(format!("{:?}", state.caches), caches);

        Ok(())
      })
      .expect("the game goes on");
  }

  for _ in 0..200 {
    stepper.step([]).expect("a step");
    untouched.step([]).expect("a step");
  }

  assert_eq!(
    GameStateDigest::of(stepper.get_time().tick, stepper.get_state()),
    GameStateDigest::of(untouched.get_time().tick, untouched.get_state())
  );
}
