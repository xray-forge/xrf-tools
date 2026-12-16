//! A save's body loaded in place of the game's state through the proof of its digest.

use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SavePlayer};
use xrf_game_state::fixtures::fixture_states::{save_context, squad_state};
use xrf_game_state::{GameSaveContext, GameSaveLoad, GameSaveProof, GameSaved, GameState, GameStateDigest};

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
