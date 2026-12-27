//! State machines of the world in a whole game: when each moves, what it wakes and what a save keeps.

use std::time::Duration;

use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_script::LogicSource;
use xrf_game_serialization::{StateKeyChanges, StateReadNote};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{state, static_data_mut, world_command};
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;

const TICK: Duration = Duration::from_millis(10);

/// A quest that hands its scanner's end on to itself, and a rule that waits for its end.
const QUEST: &str = "\
[fact.placed]

[fact.paid]

[state_machine.quest]
initial = offered
autostart = true
states.offered.transitions.scanning = { if = placed, to = scanning }
states.scanning.enter.1 = { action = start_state_machine, state_machine = quest.scanner }
states.scanning.transitions.done = { if = in_state(quest.scanner, ready), to = done }
states.done.final = true

[state_machine.quest.scanner]
initial = warming
states.warming.transitions.ready = { when.after = 0.05, to = ready }
states.ready.final = true

[rule.quest_reward]
if = in_state(quest, done)
do.1 = { action = set_fact, fact = paid }
";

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

fn set(fact: &str, value: &str) -> GameCommand {
  world_command(GameWorldCommand::SetFact {
    fact: String::from(fact),
    value: Some(String::from(value)),
  })
}

fn enter(state_machine: &str, state: Option<&str>) -> GameCommand {
  world_command(GameWorldCommand::EnterState {
    state_machine: String::from(state_machine),
    state: state.map(String::from),
  })
}

fn step(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

/// Returns what fired, oldest first: `12 quest scanning`, or `13 reward` for a rule.
fn list_fired(game: &GameState) -> Vec<String> {
  let data = &game.static_data;
  let mut fired: Vec<String> = game
    .logic_trace
    .iter()
    .map(|firing| match &firing.source {
      LogicSource::Rule(rule) => format!("{} {}", firing.tick, data.world_rules.get(*rule).expect("a rule").name),
      LogicSource::StateMachine { state_machine, to, .. } => {
        let name: &str = &data.state_machines.get(*state_machine).expect("a state machine").name;

        format!("{} {name} {to}", firing.tick)
      }
    })
    .collect();

  fired.reverse();

  fired
}

fn encode(game: &GameState) -> Vec<u8> {
  game
    .take_saved()
    .encode(&game.static_data.get_state_keys())
    .expect("a save")
}

fn load(definitions: &str, body: &[u8]) -> GameState {
  let mut loaded: GameState = open(definitions);
  let (mut saved, notes): (GameSaved, Vec<StateReadNote>) = loaded.read_saved(body).expect("read");

  assert!(notes.is_empty(), "{notes:?}");
  saved.reconcile(&loaded.static_data, &StateKeyChanges::default());
  loaded.load_saved(saved).expect("loaded");

  loaded
}

#[test]
fn moves_a_chain_one_transition_a_tick_by_facts_time_and_each_other() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(QUEST));

  step(&mut stepper, 2);
  stepper.step([set("placed", "true")]).expect("a step");
  step(&mut stepper, 12);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 quest offered",
      "2 quest scanning",
      "3 quest.scanner warming",
      "8 quest.scanner ready",
      "9 quest done",
      "10 quest_reward",
    ]
  );
}

/// The save comes while the scanner counts its time, which goes on from there.
#[test]
fn a_load_goes_on_at_the_tick_the_game_would_have() {
  let mut played: LoopStepper<GameState> = LoopStepper::new(TICK, open(QUEST));

  played.step([set("placed", "true")]).expect("a step");
  step(&mut played, 3);

  let body: Vec<u8> = encode(played.get_state());
  let mut loaded: LoopStepper<GameState> = LoopStepper::new(TICK, open(QUEST));

  loaded
    .restore(played.get_time().tick, |game| {
      *game = load(QUEST, &body);

      Ok(())
    })
    .expect("restored");

  for _ in 0..8 {
    let tick: u64 = played.get_time().tick;

    assert_eq!(loaded.get_time().tick, tick);
    assert_eq!(
      GameStateDigest::of(tick, loaded.get_state()),
      GameStateDigest::of(tick, played.get_state())
    );
    step(&mut played, 1);
    step(&mut loaded, 1);
  }

  let fired: Vec<String> = list_fired(loaded.get_state());

  assert!(
    fired.last().is_some_and(|last| last.ends_with("quest_reward")),
    "{fired:?}"
  );
}

#[test]
fn takes_one_transition_a_tick_when_each_state_would_be_left_at_once() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    open(
      "\
[fact.dark]

[state_machine.lamp]
initial = off
autostart = true
states.off.transitions.lit = { if = not dark, to = lit }
states.lit.transitions.off = { if = not dark, to = off }
",
    ),
  );

  step(&mut stepper, 4);
  assert_eq!(
    list_fired(stepper.get_state()),
    ["0 lamp off", "1 lamp lit", "2 lamp off", "3 lamp lit"]
  );
}

#[test]
fn evaluates_a_time_that_passed_again_when_its_condition_changes_and_an_interval_from_entering() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    open(
      "\
[fact.met]

[state_machine.late]
initial = waiting
autostart = true
states.waiting.transitions.gone = { when.after = 0.03, if = met, to = gone }
states.gone.final = true

[state_machine.pulse]
initial = beating
autostart = true
states.beating.transitions.beating = { when.every = 0.04, if = not met, to = beating }
",
    ),
  );

  step(&mut stepper, 6);
  stepper.step([set("met", "true")]).expect("a step");
  step(&mut stepper, 6);

  assert_eq!(
    list_fired(stepper.get_state()),
    ["0 late waiting", "0 pulse beating", "4 pulse beating", "6 late gone"]
  );
}

#[test]
fn enters_a_state_by_command_and_starts_again_only_once_finished() {
  const DOOR: &str = "\
[fact.met]

[state_machine.door]
initial = shut
states.shut.transitions.open = { if = met, to = open }
states.open.final = true

[rule.opens]
when.every = 0.05
do.1 = { action = start_state_machine, state_machine = door }
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(DOOR));

  // The rule asks at tick 5, for 6; it asks again at 10, while the door runs, and at 15, once it is open.
  step(&mut stepper, 12);
  stepper.step([enter("door", Some("open"))]).expect("a step");
  step(&mut stepper, 5);

  let fired: Vec<String> = list_fired(stepper.get_state());
  let doors: Vec<&String> = fired.iter().filter(|line| line.contains("door")).collect();

  assert_eq!(doors, ["6 door shut", "12 door open", "16 door shut"]);

  let refused = |command: GameCommand| -> String {
    let mut game: GameState = open(DOOR);

    format!("{:?}", game.apply(command))
  };

  assert!(refused(enter("dor", None)).contains("Undeclared"));
  assert!(refused(enter("door", Some("ajar"))).contains("UnknownState"));
}

#[test]
fn a_save_drops_a_state_that_is_gone_and_the_state_machine_starts_anew() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(QUEST));

  stepper.step([set("placed", "true")]).expect("a step");
  step(&mut stepper, 1);

  let changed: String = QUEST.replace("scanning", "searching");
  let mut loaded: LoopStepper<GameState> = LoopStepper::new(TICK, load(&changed, &encode(stepper.get_state())));

  step(&mut loaded, 1);
  assert_eq!(
    list_fired(loaded.get_state()),
    ["0 quest.scanner warming", "0 quest offered"],
    "the scanner's start was saved, and its state is still there"
  );
}

#[test]
fn stays_in_the_state_a_shared_transition_leads_to_while_its_condition_holds() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    open(
      "\
[fact.robbed]

[state_machine.camp]
initial = calm
autostart = true
transitions.angry = { if = robbed, to = angry }
states.calm.transitions.asleep = { when.after = 3600, to = asleep }
states.angry.transitions.asleep = { when.after = 0.03, to = asleep }
states.asleep.final = true
",
    ),
  );

  step(&mut stepper, 2);
  stepper.step([set("robbed", "true")]).expect("a step");
  step(&mut stepper, 5);

  assert_eq!(
    list_fired(stepper.get_state()),
    ["0 camp calm", "2 camp angry", "5 camp asleep"],
    "entered once, so its time passes"
  );
}

#[test]
fn counts_each_time_from_entering_the_state_down_to_a_single_tick() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    open(
      "\
[fact.met]

[state_machine.door]
initial = shut
autostart = true
states.shut.transitions.open = { when.after = 0.01, to = open }
states.open.transitions.done = { when.every = 0.01, if = met, to = done }
states.done.final = true

[state_machine.pulse]
initial = beating
autostart = true
states.beating.transitions.beaten = { when.every = 0.04, to = beaten }
states.beating.transitions.resting = { if = met, to = resting }
states.resting.transitions.beating = { if = met, to = beating }
states.beaten.final = true
",
    ),
  );

  step(&mut stepper, 2);
  stepper
    .step([set("met", "true"), enter("pulse", Some("resting"))])
    .expect("a step");
  stepper.step([set("met", "false")]).expect("a step");
  stepper.step([enter("pulse", Some("beating"))]).expect("a step");
  step(&mut stepper, 6);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 door shut",
      "0 pulse beating",
      "1 door open",
      "2 pulse resting",
      "2 door done",
      "4 pulse beating",
      "8 pulse beaten",
    ],
    "the time of an earlier stay in the state is not counted"
  );
}
