//! Loads of a save's body into the game's state, proven or refused.

use std::sync::Arc;

use xrf_collections::BTreeSet;
use xrf_error::XrfError;
use xrf_game_loop::LoopStepper;
use xrf_game_save::{SaveHeader, SaveLevel, SaveMoment, SaveName, SavePlayer};
use xrf_game_script::{EventDefinitions, HandlerSubscriptions, LogicSource, ScriptHooks, ScriptModule};
use xrf_game_serialization::StateReadNote;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{
  NEXT_LEVEL, STEP, hooked_state, set_fact, squad_state, state, static_data_mut,
};
use xrf_game_state::{GameDefinitions, GameSaved, GameState, GameStateDigest};

use crate::fixtures::fixture_saves::save_context;
use crate::save::file::game_save_context::GameSaveContext;
use crate::save::file::game_save_load::GameSaveLoad;
use crate::save::file::game_save_proof::GameSaveProof;
use crate::save::file::game_save_snapshot::GameSaveSnapshot;

/// A build with uncommitted changes can only keep the save, not prove it.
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
      entity: String::from("actor"),
      health: 1.0,
    },
    seed: 0,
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
  elsewhere.saved.level.graph_level = Some(*NEXT_LEVEL);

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

/// Returns the fixture game with the facts, rules and state machines of `definitions`.
fn open(definitions: &str) -> GameState {
  let GameDefinitions {
    facts,
    rules,
    state_machines,
    ..
  } = read_definitions(definitions);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;
  data.state_machines = state_machines;

  game
}

/// Returns the rules that fired and the states entered since the load, in order.
fn list_fired(game: &GameState) -> Vec<String> {
  let mut fired: Vec<String> = game
    .logic_trace
    .iter()
    .map(|firing| match &firing.source {
      LogicSource::Rule(rule) => game.static_data.world_rules.get(*rule).expect("a rule").name.clone(),
      LogicSource::StateMachine { to, .. } | LogicSource::Objective { objective: to, .. } => to.clone(),
    })
    .collect();

  fired.reverse();

  fired
}

#[test]
fn loads_into_changed_definitions_and_evaluates_what_they_changed() {
  const SAVED: &str = "\
[fact.done]

[fact.gate_open]

[fact.lost]

[fact.paid]

[fact.robbed]

[rule.corrected]
if = fact.done
do = set_fact(paid)

[rule.gate]
if = fact.gate_open
do = set_fact(paid)

[rule.held]
if = fact.robbed
do = set_fact(lost)

[rule.named]
if = fact.robbed
do = set_fact(paid)

[state_machine.siege]
initial = waiting
autostart = true
states.waiting.transitions.fallen = { after = 3600, to = fallen }
states.fallen.final = true
";
  let changed: String = SAVED
    .replace("[fact.lost]\n\n", "")
    .replace("set_fact(lost)", "set_fact(paid)")
    .replace("if = fact.done", "if = fact.robbed")
    .replace("[fact.gate_open]", "[fact.gate_open]\ndefault = true")
    .replace("[rule.named]", "[rule.renamed]")
    .replace("after = 3600", "after = 0.02");
  let mut played: LoopStepper<GameState> = LoopStepper::new(STEP, open(SAVED));

  played.step([set_fact("robbed", None)]).expect("a step");

  for _ in 0..8 {
    played.step([]).expect("a step");
  }

  let tick: u64 = played.get_time().tick;
  let context: GameSaveContext = save_context(&played.get_state().static_data);
  let snapshot: GameSaveSnapshot = GameSaveSnapshot::take(&played);
  let header: SaveHeader = snapshot.create_header(&context, &SaveName::new("Changed").expect("a name"), 0);
  let body: Vec<u8> = snapshot.saved.encode(&context.get_keys()).expect("a save");
  let same: GameSaveLoad = GameSaveLoad::apply(&mut open(SAVED), &header, &body, &context).expect("loaded");

  assert!(same.differences.is_empty(), "{:?}", same.differences);
  assert_eq!(same.proof, GameSaveProof::Proven);

  let mut game: GameState = open(&changed);
  let context: GameSaveContext = save_context(&game.static_data);
  let load: GameSaveLoad = GameSaveLoad::apply(&mut game, &header, &body, &context).expect("loaded");
  let differences: Vec<String> = load.differences.iter().map(ToString::to_string).collect();

  assert_eq!(
    differences,
    [
      "The game's facts changed: 1 gone (lost), what named them dropped; 1 changed (gate_open)",
      "The game's rules changed: 1 gone (named), what named them dropped; 2 changed (corrected, held); 1 added",
      "The game's state_machines changed: 1 changed (siege)",
    ]
  );
  assert_eq!(
    load.notes,
    [
      "An entry naming facts 'lost', which the game no longer has, is dropped",
      "An entry naming rules 'named', which the game no longer has, is dropped",
    ]
  );

  let mut loaded: LoopStepper<GameState> = LoopStepper::at(STEP, tick, game);

  loaded.step([]).expect("a step");
  assert_eq!(
    list_fired(loaded.get_state()),
    ["corrected", "gate", "renamed", "fallen"],
    "a rule whose condition held before and holds still has nothing new to say"
  );
}

/// A subscription to a handler that is gone ends before the loaded state is compared with the save.
#[test]
fn a_save_of_a_game_with_other_scripts_loses_their_subscriptions_and_stays_kept() {
  let mut game: GameState = hooked_state();
  let mut module: ScriptModule = ScriptModule::new("test");

  module.add_object_handler("target_died", "death", Arc::new(|_, _| Ok(())));
  game.hooks.scripts = ScriptHooks::resolve(&[module], &EventDefinitions::default()).expect("modules that fit");
  game.world.stores.scripts.subscriptions.insert(
    game.world.player,
    HandlerSubscriptions {
      handlers: BTreeSet::from([Arc::from("target_died")]),
    },
    0,
  );

  let played: LoopStepper<GameState> = LoopStepper::new(STEP, game);
  let context: GameSaveContext = save_context(&played.get_state().static_data);
  let snapshot: GameSaveSnapshot = GameSaveSnapshot::take(&played);
  let header: SaveHeader = snapshot.create_header(&context, &SaveName::new("Scripted").expect("a name"), 0);
  let body: Vec<u8> = snapshot.saved.encode(&context.get_keys()).expect("a save");
  let mut unscripted: GameState = hooked_state();
  let load: GameSaveLoad = GameSaveLoad::apply(&mut unscripted, &header, &body, &context).expect("loaded");

  assert_eq!(
    load.notes,
    ["1 subscribed objects lose the handler 'target_died', which no script defines for single objects"]
  );
  assert_ne!(load.proof, GameSaveProof::Parted);
  assert!(unscripted.world.stores.scripts.subscriptions.is_empty());
}

#[test]
fn tells_once_what_the_read_accepted_many_times() {
  let skipped: StateReadNote = StateReadNote::Skipped {
    owner: "ObjectRecord",
    field: String::from("mood"),
  };
  let dropped: StateReadNote = StateReadNote::Dropped {
    space: String::from("effects"),
    key: String::from("psy"),
  };

  assert_eq!(
    GameSaveLoad::describe_read(&[skipped.clone(), dropped, skipped.clone(), skipped]),
    [
      "ObjectRecord's field 'mood' in the save is read by nothing and skipped, 3 times",
      "An entry naming effects 'psy', which the game no longer has, is dropped",
    ]
  );
}
