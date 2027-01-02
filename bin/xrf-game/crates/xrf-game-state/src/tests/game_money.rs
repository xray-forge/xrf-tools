//! Money in a whole game: who has it, what a payment refuses, what waits for it, and what a save keeps.

use std::sync::Arc;
use std::time::Duration;

use xrf_game_facts::{FactValue, FactValues};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateReadNote;

use crate::fixtures::definition_fixtures::{list_issues, read_definitions};
use crate::fixtures::fixture_states::{player_id, run_action, state, static_data_mut};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;

const TICK: Duration = Duration::from_millis(10);

const DEFINITIONS: &str = "\
[fact.bribes]
type = integer

[loadout.advance]
money = 300

[quest.bribe]
starts.rich = { if = money(actor) >= 500, to = offered }

[quest.bribe.states]
offered.enter = take_money(actor, 500)
offered.transitions.broke = { if = money(actor) < 500, to = done }

[rule.bribes]
if = money(actor) >= 500
do = increment_fact(bribes)
";

fn open() -> GameState {
  let GameDefinitions {
    facts,
    rules,
    state_machines,
    creatures,
    ..
  } = read_definitions(DEFINITIONS);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;
  data.state_machines = state_machines;
  data.inventory.loadouts = creatures.loadouts;
  game.world.objects.bring_online(player_id(), 0);

  game
}

fn act(stepper: &mut LoopStepper<GameState>, action: &str, object: ObjectId, parameters: &[(&str, &str)]) {
  stepper
    .step([run_action(action, Some(object), parameters)])
    .expect("a step");
}

fn get_money(stepper: &LoopStepper<GameState>) -> u32 {
  stepper.get_state().get_inventory().get_money(player_id())
}

fn get_quest_state(stepper: &LoopStepper<GameState>) -> &str {
  let quest = stepper.get_state().progress.state_machines.iter().next();

  &quest.expect("the quest").state
}

fn get_bribes(stepper: &LoopStepper<GameState>) -> i32 {
  let game: &GameState = stepper.get_state();

  let facts: FactValues<'_> = FactValues::new(&game.static_data.facts, &game.progress.facts);

  match game.static_data.facts.find("bribes").and_then(|fact| facts.get(fact)) {
    Some(FactValue::Integer(count)) => *count,
    other => panic!("{other:?}"),
  }
}

#[test]
fn money_is_given_and_taken_whole_or_not_at_all() {
  let mut game: GameState = open();

  static_data_mut(&mut game).state_machines = Arc::default();

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, game);

  act(&mut stepper, "give_loadout", player_id(), &[("loadout", "advance")]);
  act(&mut stepper, "give_money", player_id(), &[("amount", "100")]);
  assert_eq!(get_money(&stepper), 400, "a loadout's money adds to what there is");

  act(&mut stepper, "take_money", player_id(), &[("amount", "401")]);
  assert_eq!(get_money(&stepper), 400, "one that has less pays nothing");

  act(&mut stepper, "take_money", player_id(), &[("amount", "400")]);
  assert_eq!(get_money(&stepper), 0);

  act(&mut stepper, "give_money", player_id(), &[("amount", "300")]);
  act(&mut stepper, "give_money", player_id(), &[("amount", "2147483647")]);
  assert_eq!(get_money(&stepper), i32::MAX.unsigned_abs(), "nobody has more");
}

#[test]
fn a_quest_that_waits_for_money_hears_of_it_after_a_save_and_takes_its_price() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open());

  stepper.step([]).expect("a step");
  stepper.step([]).expect("a step");
  act(&mut stepper, "give_money", player_id(), &[("amount", "499")]);
  stepper.step([]).expect("a step");
  assert_eq!(get_quest_state(&stepper), "waiting");

  act(&mut stepper, "give_money", player_id(), &[("amount", "1")]);
  assert_eq!(get_quest_state(&stepper), "offered");
  assert_eq!(get_bribes(&stepper), 1);

  let game: &GameState = stepper.get_state();
  let tick: u64 = stepper.get_time().tick;
  let body: Vec<u8> = game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save");
  let mut loaded: GameState = open();
  let (saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(&body).expect("read");

  assert!(notes.is_empty(), "{notes:?}");
  loaded.load_saved(saved).expect("loaded");
  assert_eq!(GameStateDigest::of(tick, &loaded), GameStateDigest::of(tick, game));
  stepper
    .restore(tick, |game| {
      *game = loaded;

      Ok(())
    })
    .expect("the loaded game");

  for _ in 0..4 {
    stepper.step([]).expect("a step");
  }

  assert_eq!(get_money(&stepper), 0);
  assert_eq!(get_quest_state(&stepper), "done");

  // The rule runs again only if the loaded game told it that the quest took the money.
  act(&mut stepper, "give_money", player_id(), &[("amount", "500")]);
  assert_eq!(get_bribes(&stepper), 2);
}

#[test]
fn refuses_an_amount_that_is_no_money() {
  for amount in ["0", "-5", "1.5", "2147483648"] {
    let issues: Vec<String> = list_issues(&format!("[rule.pay]\non = death\ndo = give_money(actor, {amount})\n"));

    assert!(
      issues.len() == 1 && issues[0].contains("amount"),
      "{amount}: {issues:?}"
    );
  }
}
