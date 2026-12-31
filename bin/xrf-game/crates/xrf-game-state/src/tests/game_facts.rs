//! Facts set by commands and scripts, and kept by saves and across levels.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_definition::{DefinitionPart, DefinitionReference, DefinitionValue};
use xrf_game_facts::{FactDefinitions, FactValue, FactValues};
use xrf_game_loop::{LoopOutcome, LoopState, LoopStepper};
use xrf_game_script::{AddFactAction, FactSetting, GameAction, GameActionError, GameObjectApi, SetFactAction};
use xrf_game_serialization::{StateKeyChanges, StateReadNote};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{state, static_data_mut, world_command};
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

const FACTS: &str = "[fact.brought]\ntype = integer\n\n[fact.robbed]\n";

fn declared(definitions: &str) -> GameState {
  let mut game: GameState = state();

  static_data_mut(&mut game).facts = read_definitions(definitions).facts;

  game
}

fn set(fact: &str, value: Option<&str>) -> GameCommand {
  world_command(GameWorldCommand::SetFact {
    fact: String::from(fact),
    value: value.map(String::from),
  })
}

fn get(game: &GameState, name: &str) -> FactValue {
  let definitions: &FactDefinitions = &game.static_data.facts;

  definitions
    .find(name)
    .and_then(|fact| FactValues::new(definitions, &game.progress.facts).get(fact))
    .cloned()
    .expect("a declared fact")
}

#[test]
fn sets_facts_by_commands_alike_on_two_runs_and_refuses_an_undeclared_one() {
  let played = || -> LoopStepper<GameState> {
    let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), declared(FACTS));

    stepper
      .step([set("robbed", None), set("brought", Some("3"))])
      .expect("a step");
    stepper
  };
  let stepper: LoopStepper<GameState> = played();
  let game: &GameState = stepper.get_state();

  assert_eq!(get(game, "robbed"), FactValue::Boolean(true));
  assert_eq!(get(game, "brought"), FactValue::Integer(3));
  assert_eq!(
    GameStateDigest::of(1, game),
    GameStateDigest::of(1, played().get_state())
  );

  let LoopOutcome::Refused(refusal) = declared(FACTS).apply(set("robed", None)) else {
    panic!("no fact is named so");
  };

  assert_eq!(
    refusal.to_string(),
    "no definition declares a fact 'robed'; did you mean 'robbed'?"
  );
}

#[test]
fn sets_a_fact_by_its_action_and_reports_a_value_the_fact_does_not_take() {
  let mut game: GameState = declared(FACTS);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let action = |value: &str| SetFactAction {
    fact: DefinitionReference::parse("brought").expect("a name"),
    value: Some(FactSetting::of_text(value)),
  };

  assert_eq!(action("2").run(&mut api, ()), Ok(()));
  assert!(matches!(action("two").run(&mut api, ()), Err(GameActionError::Fact(_))));

  let add = |fact: &str, amount: i32| AddFactAction {
    fact: DefinitionReference::parse(fact).expect("a name"),
    amount,
  };

  assert_eq!(add("brought", 3).run(&mut api, ()), Ok(()));
  assert_eq!(add("brought", -1).run(&mut api, ()), Ok(()));
  assert!(matches!(
    add("robbed", 1).run(&mut api, ()),
    Err(GameActionError::Fact(_))
  ));
  api.close();

  assert_eq!(get(&game, "brought"), FactValue::Integer(4));
  assert_eq!(SetFactAction::describe().fields.len(), 2);
}

/// The save's `brought` is a boolean in the game it loads into, and its `robbed` is declared no more.
#[test]
fn loads_saved_facts_into_changed_definitions_at_the_defaults_they_do_not_fit() {
  let mut game: GameState = declared(FACTS);

  game.apply(set("robbed", None));
  game.apply(set("brought", Some("3")));

  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut same: GameState = declared(FACTS);
  let (saved, _): (GameSaved, Vec<StateReadNote>) = same.read_saved(&body).expect("read");

  same.load_saved(saved).expect("loaded");
  assert_eq!(GameStateDigest::of(0, &same), GameStateDigest::of(0, &game));

  let mut changed: GameState = declared("[fact.brought]\n");
  let (mut saved, notes): (GameSaved, Vec<StateReadNote>) = changed.read_saved(&body).expect("read");

  assert_eq!(notes.len(), 2, "its value and its change: {notes:?}");
  assert_eq!(
    saved.reconcile(&changed.static_data, &StateKeyChanges::default()),
    ["Fact 'brought' starts at its default: '3' is of another type"]
  );
  changed.load_saved(saved).expect("loaded");
  assert_eq!(get(&changed, "brought"), FactValue::Boolean(false));
  assert_eq!(Arc::strong_count(&changed.static_data.facts), 1);
}
