//! State machines of the world in a whole game: when each moves, what it wakes and what a save keeps.

use std::time::Duration;

use xrf_game_definition::{DefinitionReference, DefinitionValue};
use xrf_game_facts::{FactValue, FactValues};
use xrf_game_loop::{LoopState, LoopStepper};
use xrf_game_objects::ObjectId;
use xrf_game_script::{
  EmittedEvent, EventError, GameAction, GameActionCommand, GameActionError, GameObjectApi, LogicSource, LogicStats,
  StartStateMachineAction, StateMachineError,
};
use xrf_game_serialization::{StateKeyChanges, StateReadNote};

use crate::fixtures::definition_fixtures::read_definitions;
use crate::fixtures::fixture_states::{emit_event, run_action, set_fact, state, static_data_mut, world_command};
use crate::fixtures::sync_test_stepper::SyncTestStepper;
use crate::spawn::game_definitions::GameDefinitions;
use crate::state::digest::game_state_digest::GameStateDigest;
use crate::state::game_command::GameCommand;
use crate::state::game_saved::GameSaved;
use crate::state::game_state::GameState;
use crate::state::game_world_command::GameWorldCommand;
use crate::time::game_clock::GameClock;
use crate::time::game_time_command::GameTimeCommand;

const TICK: Duration = Duration::from_millis(10);

/// A quest that hands its scanner's end on to itself, and a rule that waits for its end.
const QUEST: &str = "\
[fact.placed]

[fact.paid]

[state_machine.quest]
initial = offered
autostart = true
states.offered.transitions.scanning = { if = fact.placed, to = scanning }
states.scanning.enter = start_state_machine(quest.scanner)
states.scanning.transitions.done = { if = in_state(quest.scanner, ready), to = done }
states.done.final = true

[state_machine.quest.scanner]
initial = warming
states.warming.transitions.ready = { after = 0.05, to = ready }
states.ready.final = true

[rule.quest_reward]
if = in_state(quest, done)
do = set_fact(paid)
";

/// Returns the fixture game with the facts, rules and state machines of `definitions`.
fn open(definitions: &str) -> GameState {
  let GameDefinitions {
    facts,
    events,
    rules,
    state_machines,
    ..
  } = read_definitions(definitions);
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.events = events;
  data.world_rules = rules;
  data.state_machines = state_machines;

  game
}

fn set(fact: &str, value: &str) -> GameCommand {
  set_fact(fact, Some(value))
}

fn enter(state_machine: &str, state: Option<&str>) -> GameCommand {
  let parameters: Vec<(&str, &str)> = std::iter::once(("state_machine", state_machine))
    .chain(state.map(|state| ("state", state)))
    .collect();

  run_action("enter_state", None, &parameters)
}

/// Starts the state machine `state_machine` for the object `subject`.
fn start_for(state_machine: &str, subject: u64) -> GameCommand {
  run_action(
    "enter_state",
    ObjectId::of_raw(subject),
    &[("state_machine", state_machine)],
  )
}

fn emit(event: &str, subject: Option<u64>) -> GameCommand {
  emit_event(event, subject.map(|subject| ("subject", subject)))
}

/// Returns the state of the state machine `name` for each subject, in subject order: `3 shut`.
fn list_states(game: &GameState, name: &str) -> Vec<String> {
  let id = game.static_data.state_machines.find(name).expect("a state machine");

  game
    .progress
    .state_machines
    .list_instances(id)
    .iter()
    .map(|row| format!("{} {}", row.id.subject.expect("a subject"), row.state))
    .collect()
}

fn step(stepper: &mut LoopStepper<GameState>, ticks: usize) {
  for _ in 0..ticks {
    stepper.step([]).expect("a step");
  }
}

/// Returns what fired, oldest first: `12 quest scanning`, `12 door open 7` for a subject, or `13 reward` for a rule.
fn list_fired(game: &GameState) -> Vec<String> {
  let data = &game.static_data;
  let mut fired: Vec<String> = game
    .logic_trace
    .iter()
    .map(|firing| match &firing.source {
      LogicSource::Rule(rule) => format!("{} {}", firing.tick, data.world_rules.get(*rule).expect("a rule").name),
      LogicSource::StateMachine { id, to, .. } | LogicSource::Objective { id, objective: to, .. } => {
        let name: &str = &data.state_machines.get(id.state_machine).expect("a state machine").name;
        let subject: String = id.subject.map(|subject| format!(" {subject}")).unwrap_or_default();

        format!("{} {name} {to}{subject}", firing.tick)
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
  saved.reconcile(&loaded, &StateKeyChanges::default());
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
states.off.transitions.lit = { if = not fact.dark, to = lit }
states.lit.transitions.off = { if = not fact.dark, to = off }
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
states.waiting.transitions.gone = { after = 0.03, if = fact.met, to = gone }
states.gone.final = true

[state_machine.pulse]
initial = beating
autostart = true
states.beating.transitions.beating = { every = 0.04, if = not fact.met, to = beating }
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
states.shut.transitions.open = { if = fact.met, to = open }
states.open.final = true

[rule.opens]
every = 0.05
do = start_state_machine(door)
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

  assert!(refused(enter("dor", None)).contains("did you mean 'door'?"));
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
transitions.angry = { if = fact.robbed, to = angry }
states.calm.transitions.asleep = { after = 3600, to = asleep }
states.angry.transitions.asleep = { after = 0.03, to = asleep }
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
states.shut.transitions.open = { after = 0.01, to = open }
states.open.transitions.done = { every = 0.01, if = fact.met, to = done }
states.done.final = true

[state_machine.pulse]
initial = beating
autostart = true
states.beating.transitions.beaten = { every = 0.04, to = beaten }
states.beating.transitions.resting = { if = fact.met, to = resting }
states.resting.transitions.beating = { if = fact.met, to = beating }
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

/// Doors that open at a hit on each, shut again and are sealed by an alarm for all.
const DOORS: &str = "\
[event.alarm]

[fact.last]
type = object

[fact.opened]
type = integer

[fact.seen]

[state_machine.door]
initial = shut
subject = true
transitions.sealed = { on = alarm, to = sealed }
states.shut.transitions.open = { on = hit, to = open, do = set_fact(last, event.subject) }
states.open.enter = increment_fact(opened)
states.open.transitions.shut = { after = 0.03, if = param.subject == fact.last, to = shut }
states.sealed.final = true

[rule.start]
on = death
do = start_state_machine(door, object = event.subject)

[rule.alarmed]
on = hit
if = fact.opened == 1000
do = emit_event(alarm)

[rule.watch]
if = in_state(fact.last, door, open)
do = set_fact(seen)
";

fn get(game: &GameState, name: &str) -> FactValue {
  let definitions = &game.static_data.facts;

  FactValues::new(definitions, &game.progress.facts)
    .get(definitions.find(name).expect("a fact"))
    .cloned()
    .expect("a value")
}

#[test]
fn runs_one_definition_for_several_subjects_each_moved_by_its_own_events() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(DOORS));

  stepper
    .step([start_for("door", 7), start_for("door", 3)])
    .expect("a step");
  stepper.step([emit("hit", Some(7))]).expect("a step");
  step(&mut stepper, 1);

  assert_eq!(list_states(stepper.get_state(), "door"), ["3 shut", "7 open"]);
  assert_eq!(
    get(stepper.get_state(), "last"),
    FactValue::Object(Some(ObjectId::of_index(7)))
  );
  assert_eq!(get(stepper.get_state(), "seen"), FactValue::Boolean(true));

  // A hit on somebody without a door, and one on nobody, open none; the alarm is about nobody and concerns all.
  stepper.step([emit("hit", Some(2)), emit("hit", None)]).expect("a step");
  step(&mut stepper, 3);
  assert_eq!(list_states(stepper.get_state(), "door"), ["3 shut", "7 shut"]);
  stepper.step([emit("alarm", None)]).expect("a step");

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 door shut 7",
      "0 door shut 3",
      "1 door open 7",
      "2 watch",
      "4 door shut 7",
      "7 door sealed 3",
      "7 door sealed 7",
    ]
  );
  assert_eq!(get(stepper.get_state(), "opened"), FactValue::Integer(1));
}

/// A guard asks for its own post, and a deputy for that of the boss too. One that was looked at in vain would count.
#[test]
fn a_change_wakes_only_the_subject_it_concerns_unless_another_is_asked_about() {
  const POSTS: &str = "\
[fact.boss]
type = object

[state_machine.post]
initial = held
subject = true
states.held.transitions.left = { on = hit, to = left }
states.left.final = true

[state_machine.guard]
initial = calm
subject = true
states.calm.transitions.alarmed = { if = in_state(param.subject, post, left), to = alarmed }
states.alarmed.final = true

[state_machine.deputy]
initial = calm
subject = true
states.calm.transitions.alarmed = { if = in_state(fact.boss, post, left) and in_state(param.subject, post, held), to = alarmed }
states.alarmed.final = true

[rule.posted]
on = death
do = start_state_machine(post, object = event.subject), start_state_machine(guard, object = event.subject), start_state_machine(deputy, object = event.subject)
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(POSTS));
  // Returns how many transitions the step after `command` looks at, which hears of the post that it leaves.
  let count_woken = |stepper: &mut LoopStepper<GameState>, command: GameCommand| -> u64 {
    stepper.step([command]).expect("a step");

    let before: LogicStats = stepper.get_state().logic_trace.get_stats();

    step(stepper, 1);
    stepper.get_state().logic_trace.get_stats().triggered - before.triggered
  };

  stepper
    .step(
      ["post", "guard"]
        .into_iter()
        .flat_map(|name| [3, 7].map(|subject| start_for(name, subject))),
    )
    .expect("a step");
  step(&mut stepper, 2);
  assert_eq!(count_woken(&mut stepper, emit("hit", Some(3))), 1);
  assert_eq!(list_states(stepper.get_state(), "guard"), ["3 alarmed", "7 calm"]);

  stepper
    .step([
      set("boss", "7"),
      start_for("post", 3),
      start_for("deputy", 3),
      start_for("deputy", 7),
    ])
    .expect("a step");
  step(&mut stepper, 2);
  assert_eq!(
    count_woken(&mut stepper, emit("hit", Some(7))),
    3,
    "a guard and both deputies"
  );
  assert_eq!(list_states(stepper.get_state(), "guard"), ["3 alarmed", "7 alarmed"]);
  assert_eq!(list_states(stepper.get_state(), "deputy"), ["3 alarmed", "7 calm"]);
}

/// A lock that takes two keys in either order, and counts three knocks.
const LOCK: &str = "\
[fact.knocks]
type = integer

[event.first]

[event.second]

[event.knock]

[state_machine.lock]
initial = shut
states.shut.transitions.by_first = { on = first, to = took_first }
states.shut.transitions.by_second = { on = second, to = took_second }
states.shut.transitions.knocked = { on = knock, to = shut, do = increment_fact(knocks) }
states.took_first.transitions.open = { on = second, to = open }
states.took_second.transitions.open = { on = first, to = open }
states.open.final = true

[rule.begin]
if = fact.knocks == 0
do = start_state_machine(lock), emit_event(knock), emit_event(knock), emit_event(knock)

[rule.unlock]
if = fact.knocks == 3
do = emit_event(second), emit_event(first)
";

#[test]
fn hears_each_event_of_a_tick_in_the_state_that_the_one_before_led_to() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(LOCK));

  step(&mut stepper, 4);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 begin",
      "1 lock shut",
      "1 lock shut",
      "1 lock shut",
      "1 lock shut",
      "2 unlock",
      "3 lock took_second",
      "3 lock open",
    ],
    "the knocks were emitted beside the lock's start"
  );
}

#[test]
fn a_creature_hit_and_killed_in_one_tick_ends_dead() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(
    TICK,
    open(
      "\
[state_machine.prey]
initial = calm
subject = true
transitions.killed = { on = death, to = dead }
states.calm.transitions.hurt = { on = hit, to = wounded }
states.wounded.transitions.calm = { after = 5, to = calm }
states.dead.final = true

[rule.hunted]
on = item_added
do = start_state_machine(prey, object = event.subject)
",
    ),
  );

  stepper.step([start_for("prey", 7)]).expect("a step");
  stepper
    .step([emit("hit", Some(7)), emit("death", Some(7))])
    .expect("a step");

  assert_eq!(list_states(stepper.get_state(), "prey"), ["7 dead"]);
  assert_eq!(
    list_fired(stepper.get_state()),
    ["0 prey calm 7", "1 prey wounded 7", "1 prey dead 7"]
  );
}

#[test]
fn starts_for_the_entity_of_an_action_and_refuses_a_subject_too_many_or_missing() {
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(DOORS));

  stepper.step([emit("death", Some(7))]).expect("a step");
  step(&mut stepper, 1);
  // It runs already, so this one changes nothing.
  stepper
    .step([emit("hit", Some(7)), emit("death", Some(7))])
    .expect("a step");
  step(&mut stepper, 1);
  assert_eq!(list_states(stepper.get_state(), "door"), ["7 open"]);
  assert!(
    stepper
      .get_state()
      .logic_trace
      .iter()
      .flat_map(|firing| &firing.actions)
      .all(|action| action.error.is_none())
  );

  let refused =
    |definitions: &str, command: GameCommand| -> String { format!("{:?}", open(definitions).apply(command)) };

  assert!(refused(DOORS, enter("door", None)).contains("MissingSubject"));
  assert!(refused(DOORS, start_for("door", 90_000)).contains("the game has no object 90000"));
  assert!(refused(QUEST, start_for("quest", 7)).contains("UnexpectedSubject"));
}

#[test]
fn an_action_starts_a_state_machine_and_leaves_one_that_starts_already() {
  let mut game: GameState = open(DOORS);
  let start: GameActionCommand = GameActionCommand::new("start_state_machine").with_parameter("state_machine", "door");
  let start_for_one: GameActionCommand = start.clone().with_object(7);

  assert_eq!(game.run_action(&start_for_one), Ok(()));
  assert_eq!(game.run_action(&start_for_one), Ok(()));
  assert_eq!(
    game.run_action(&start),
    Err(GameActionError::StateMachine(StateMachineError::MissingSubject {
      state_machine: String::from("door")
    }))
  );
}

#[test]
fn an_action_starts_no_state_machine_for_what_has_left_the_game() {
  let mut game: GameState = open(DOORS);
  let mut api: GameObjectApi<'_> = game.open_scripts(0);
  let action: StartStateMachineAction = StartStateMachineAction {
    state_machine: DefinitionReference::parse("door").expect("a name"),
  };

  assert_eq!(
    action.run(&mut api, ObjectId::of_raw(999)),
    Err(GameActionError::StateMachine(StateMachineError::SubjectNotFound {
      subject: 999
    }))
  );
  api.close();
}

#[test]
fn an_action_emits_no_more_events_than_a_tick_takes() {
  let mut game: GameState = open(
    "\
[event.alarm]

[fact.raided]

[rule.warned]
if = fact.raided
do = emit_event(alarm)

[rule.heard]
on = alarm
do = set_fact(raided, false)
",
  );
  let command: GameActionCommand = GameActionCommand::new("emit_event").with_parameter("event", "alarm");

  for _ in 0..EmittedEvent::MAX_WAITING {
    assert_eq!(game.run_action(&command), Ok(()));
  }

  assert_eq!(
    game.run_action(&command),
    Err(GameActionError::Event(EventError::TooMany))
  );
}

#[test]
fn ends_with_its_subject_and_tells_who_asks_for_its_state() {
  const WATCHED: &str = "\
[fact.guard]
type = object

[fact.armed]

[fact.lost]

[fact.nobody]

[state_machine.post]
initial = held
subject = true
states.held.transitions.held = { every = 0.02, to = held }

[rule.posted]
on = death
do = start_state_machine(post, object = event.subject)

[rule.lost]
if = fact.guard != none and not in_state(fact.guard, post, held)
do = set_fact(lost)

[rule.nobody]
if = fact.armed and fact.guard == none
do = set_fact(nobody)
";
  let mut stepper: LoopStepper<GameState> = LoopStepper::new(TICK, open(WATCHED));

  stepper
    .step([start_for("post", 7), start_for("post", 3)])
    .expect("a step");
  stepper.step([set("guard", "7"), set("armed", "true")]).expect("a step");
  step(&mut stepper, 1);
  assert_eq!(get(stepper.get_state(), "lost"), FactValue::Boolean(false));
  assert_eq!(get(stepper.get_state(), "nobody"), FactValue::Boolean(false));

  let tick: u64 = stepper.get_time().tick;

  stepper
    .restore(tick, |game| {
      assert!(game.release(ObjectId::of_index(7)));

      Ok(())
    })
    .expect("released");
  assert_eq!(list_states(stepper.get_state(), "post"), ["3 held"]);

  step(&mut stepper, 6);
  assert_eq!(get(stepper.get_state(), "lost"), FactValue::Boolean(true));
  assert_eq!(get(stepper.get_state(), "nobody"), FactValue::Boolean(true));
  assert_eq!(get(stepper.get_state(), "guard"), FactValue::Object(None));

  let last: Vec<String> = list_fired(stepper.get_state());

  assert!(last.iter().any(|line| line.ends_with("post held 3")), "{last:?}");
  assert!(
    !last.iter().any(|line| line.ends_with("post held 7")
      && line
        .split(' ')
        .next()
        .is_some_and(|at| at.parse::<u64>().is_ok_and(|at| at > tick))),
    "{last:?}"
  );
}

#[test]
fn a_save_keeps_each_subject_and_a_load_drops_those_a_definition_takes_no_more() {
  let mut played: LoopStepper<GameState> = LoopStepper::new(TICK, open(DOORS));

  played
    .step([start_for("door", 7), start_for("door", 3)])
    .expect("a step");
  played.step([emit("hit", Some(7))]).expect("a step");

  let body: Vec<u8> = encode(played.get_state());
  let mut loaded: LoopStepper<GameState> = LoopStepper::new(TICK, open(DOORS));

  loaded
    .restore(played.get_time().tick, |game| {
      *game = load(DOORS, &body);

      Ok(())
    })
    .expect("restored");

  for _ in 0..5 {
    let tick: u64 = played.get_time().tick;

    assert_eq!(
      GameStateDigest::of(tick, loaded.get_state()),
      GameStateDigest::of(tick, played.get_state())
    );
    step(&mut played, 1);
    step(&mut loaded, 1);
  }

  assert_eq!(list_states(loaded.get_state(), "door"), ["3 shut", "7 shut"]);

  let single: &str = "[state_machine.door]\ninitial = shut\nautostart = true\nstates.shut.final = true\n";
  let mut other: GameState = open(single);
  let (mut saved, _): (GameSaved, Vec<StateReadNote>) = other.read_saved(&body).expect("read");
  let dropped: Vec<String> = saved.reconcile(&other, &StateKeyChanges::default());

  assert_eq!(
    dropped,
    [
      "State machine 'door' is not started: it runs for no subject any more, and ran for 3",
      "State machine 'door' is not started: it runs for no subject any more, and ran for 7",
    ]
  );
}

/// A tick is a hundred milliseconds of the game's day, and the stepper saves and loads every tick. The rule's intervals
/// count from the start of the game.
const DAY: &str = "\
[fact.looked]

[rule.hourly]
every_game = 1
do = set_fact(looked)

[state_machine.meeting]
initial = waiting
autostart = true
states.waiting.transitions.late = { after_game = 1.45, to = late }
states.late.transitions.late = { every_game = 0.5, to = late }
";

#[test]
fn waits_by_the_games_clock_at_whatever_speed_it_runs() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| open(DAY));

  stepper.run([], 12);
  stepper.step([world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
    factor: 20.0,
  }))]);
  stepper.run([], 7);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 meeting waiting",
      "9 hourly",
      "13 meeting late",
      "15 hourly",
      "16 meeting late",
      "19 meeting late",
    ]
  );
}

/// The hours skipped end many intervals, which count once, and the next comes when it would have.
#[test]
fn time_that_jumps_ahead_wakes_once_what_it_passes() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| open(DAY));

  stepper.run([], 2);
  stepper.step([world_command(GameWorldCommand::Time(GameTimeCommand::AdvanceTo {
    time_of_day: GameClock::DAY_MILLISECONDS / 2,
  }))]);
  stepper.run([], 10);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 meeting waiting",
      "2 hourly",
      "2 meeting late",
      "7 meeting late",
      "11 hourly",
      "12 meeting late",
    ]
  );
}

/// The clock speeds up in the very tick that the state is entered at.
#[test]
fn counts_from_the_game_time_of_the_tick_a_state_was_entered_at() {
  let mut stepper: SyncTestStepper = SyncTestStepper::new(|| open(DAY));

  stepper.step([world_command(GameWorldCommand::Time(GameTimeCommand::SetFactor {
    factor: 50.0,
  }))]);
  stepper.run([], 6);

  assert_eq!(
    list_fired(stepper.get_state()),
    [
      "0 meeting waiting",
      "1 hourly",
      "3 hourly",
      "3 meeting late",
      "4 meeting late",
      "5 hourly",
      "5 meeting late",
      "6 meeting late"
    ]
  );
}
