use std::sync::Arc;
use std::time::Duration;

use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::{ExpressionFieldEntry, ExpressionFieldValue, ExpressionFields};
use xrf_game_loop::LoopStepper;
use xrf_game_objects::ObjectId;
use xrf_game_script::StateMachineInstanceId;
use xrf_game_state::fixtures::combat_fixtures::set_inventory;
use xrf_game_state::fixtures::definition_fixtures::{read_definitions, read_script_definitions};
use xrf_game_state::fixtures::fixture_states::{state, static_data_mut};
use xrf_game_state::{GameDefinitions, GameState};

use crate::fixtures::fixture_server::wait_line;
use crate::read::logic::game_logic_text::GameLogicText;
use crate::read::logic::state_machine::game_state_machine_reading::GameStateMachineReading;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_the_world_s_rules_and_shows_why_each_fired() {
  let GameDefinitions { facts, rules, .. } = read_definitions(
    "\
[fact.guide]
type = object

[fact.robbed]

[rule.guide_cured]
if = fact.robbed or fact.guide != none
once = true
do = set_fact(robbed, false), set_health(fact.guide, 1)

[rule.mourning]
on = death
do = set_fact(robbed)

[rule.night]
every = 86400
if = fact.robbed
do = set_fact(robbed)

[rule.searching]
changed = guide
if = health(fact.guide) < 0.5
do = set_fact(robbed)

[rule.widowed]
if = fact.robbed and not is_alive(fact.guide)
do = set_fact(robbed)
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("logic trace").lines,
    ["No such rule or state machine has fired lately"]
  );
  assert_eq!(answer("logic rules unknown").lines, ["None of the 5 declared rules"]);
  assert_eq!(answer("action set_fact robbed").lines, ["Action set_fact is done"]);

  let trace: Vec<String> = answer("logic trace guide").lines;
  let (tick, woken) = trace[0].split_once(": ").expect("a firing");

  assert_eq!(woken, "guide_cured, robbed changed");
  assert_eq!(
    trace[1..],
    [
      "  if fact.robbed: true, reads true",
      "  if fact.guide != none: false, reads none",
      "  do set_fact(robbed, false): done",
      "  do set_health(fact.guide, 1): not done, the object it names is not there",
    ]
  );
  assert_eq!(
    answer("logic rules").lines,
    [
      format!(
        "guide_cured  when guide or robbed changes, if fact.robbed or fact.guide != none; once, spent; fired at {}",
        tick.to_lowercase()
      ),
      String::from("mourning     at each death"),
      String::from("night        every 86400 s, if fact.robbed"),
      String::from("searching    at each change of guide, if health(fact.guide) < 0.5"),
      String::from(
        "widowed      when guide or robbed or who is alive changes, if fact.robbed and not is_alive(fact.guide)"
      ),
    ]
  );

  // Nothing clears the fact now that the first rule has run its once.
  assert_eq!(answer("action set_fact robbed").lines, ["Action set_fact is done"]);
  assert_eq!(
    answer("logic rule widowed").lines[1..3],
    [
      "  do set_fact(robbed)",
      "  now holds: runs again once its condition has stopped holding and becomes true",
    ]
  );
}

#[test]
fn shows_where_a_state_machine_stands_and_what_it_waits_for_and_moves_it() {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_definitions(
    "\
[fact.met]

[state_machine.quest]
initial = offered
autostart = true
transitions.failed = { on = death, if = event.subject == actor, to = failed }
states.offered.enter = set_fact(met, false)
states.offered.transitions.quest_done = { if = fact.met, to = quest_done }
states.quest_done.final = true
states.quest_done.enter = start_state_machine(quest.spare)
states.failed.final = true

[state_machine.quest.spare]
initial = idle
states.idle.final = true
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("logic state_machines unknown").lines,
    ["None of the 2 declared state machines"]
  );
  assert_eq!(answer("action enter_state quest").lines, ["Action enter_state is done"]);

  let list: Vec<String> = answer("logic state_machines").lines;

  assert!(list[0].starts_with("quest        in offered for "), "{list:?}");
  assert_eq!(list[1], "quest.spare  not started");

  assert_eq!(
    answer("logic state_machine quest").lines[1..],
    [
      "starts quest.spare",
      "state failed (final)",
      "state offered (initial)",
      "    do set_fact(met, false)",
      "state quest_done (final)",
      "    do start_state_machine(quest.spare)",
      "> quest_done: offered -> quest_done, if fact.met; fact.met reads false",
      "> failed: any state -> failed, at each death, if event.subject == actor",
    ]
  );
  assert_eq!(answer("action set_fact met").lines, ["Action set_fact is done"]);
  assert!(
    answer("logic state_machines quest")
      .lines
      .contains(&String::from("quest        finished in quest_done"))
  );

  // The state machine it starts fires after it, on the next tick.
  let trace: Vec<String> = answer("logic trace quest").lines;
  let head: usize = trace
    .iter()
    .position(|line| line.ends_with(": quest offered -> quest_done, met changed"))
    .expect("the transition taken");

  assert_eq!(
    trace[head + 1..head + 3],
    [
      "  if fact.met: true, reads true",
      "  do start_state_machine(quest.spare): done",
    ]
  );
  assert_eq!(
    answer("logic state_machine qest").lines,
    ["no definition declares a state machine 'qest'; did you mean 'quest'?"]
  );
  assert_eq!(
    answer("action enter_state quest gone").lines,
    ["Not taken: state machine 'quest' has no state 'gone', only failed, offered, quest_done"]
  );
}

#[test]
fn names_everyone_an_event_concerns() {
  let game: GameState = state();
  // The last is gone from the game since.
  let death: ExpressionFields = [("subject", 7), ("killer", 3), ("item", 9000)]
    .map(|(field, index)| (field, ExpressionFieldValue::Object(ObjectId::of_index(index))))
    .into_iter()
    .chain([("amount", ExpressionFieldValue::Number(0.5))])
    .map(|(field, value)| ExpressionFieldEntry {
      field: Arc::from(field),
      value,
    })
    .collect();

  assert_eq!(
    GameLogicText::describe_fields(&death, &game),
    " of 7 stalker_7, killer 3 stalker_3, item 9000, amount 0.5"
  );
  assert_eq!(GameLogicText::describe_fields(&ExpressionFields::default(), &game), "");
}

#[test]
fn emits_an_event_for_the_logic_alone_and_shows_why_it_moved_nothing() {
  let GameDefinitions {
    facts,
    events,
    rules,
    state_machines,
    ..
  } = read_definitions(
    "\
[fact.mourned]

[event.told]
fields = { subject = ?object, teller = object }

[rule.mourning]
on = death
if = not event.subject != actor and event.killer != none
do = set_fact(mourned), emit_event(told, teller = actor)

[rule.hear]
on = told
do = set_fact(mourned)

[state_machine.quest]
initial = open
autostart = true
states.open.transitions.done = { on = death, if = event.killer == actor, to = done }
states.done.final = true
",
  );
  let mut game: GameState = state();
  let player: u64 = game.world.player.get_raw();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.events = events;
  data.world_rules = rules;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> Vec<String> { wait_line(&mut console.ask(line)).lines };

  assert_eq!(
    answer("action emit_event hit subject=7 attacker=3"),
    ["Not taken: the event 'hit' needs its field 'amount', which is left out"]
  );
  assert_eq!(
    answer("action emit_event hit subject=7 attacker=3 amount=much"),
    ["Not taken: cannot give 'amount' of the event 'hit': 'much' is no number"]
  );
  assert_eq!(
    answer("action emit_event hit subject=7 attacker=3 amount=0.5"),
    ["Not taken: no rule or state machine waits for 'hit', and script handlers hear it only as the game tells it"]
  );
  assert_eq!(
    answer("action emit_event weapon_fired 7 3"),
    ["'7' does not read: write name=value"]
  );
  assert_eq!(
    answer("action emit_event weapon_fired subject=7 killer=3"),
    [
      "Not taken: the event 'weapon_fired' has no field 'killer': its fields are 'subject' (object), 'weapon' (object), 'rounds' (number)"
    ]
  );
  assert_eq!(
    answer("action emit_event deth"),
    ["Not taken: parameter 'event': nothing declares [event.deth]; did you mean 'death'?"]
  );
  assert_eq!(
    answer("action emit_event death subject=7 subject=3"),
    ["'subject' is given twice"]
  );
  assert_eq!(
    answer("action emit_event death subject=90000"),
    ["Not taken: cannot give 'subject' of the event 'death': the game has no object 90000"]
  );
  assert_eq!(
    answer("action emit_event death subject=7"),
    ["Action emit_event is done"]
  );

  let rule: Vec<String> = answer("logic rule mourning");

  assert_eq!(
    rule[..4],
    [
      "mourning: at each death, if not event.subject != actor and event.killer != none",
      "  do set_fact(mourned)",
      "  do emit_event(told, teller = actor)",
      "  triggered 1, evaluated 1, fired 0 since the start or load",
    ]
  );
  assert!(rule[4].starts_with("  did not hold at tick "), "{rule:?}");
  assert!(
    rule[4].ends_with(&format!(
      ", death of 7 stalker_7: not event.subject != actor reads 7 and {player}, event.killer != none reads none"
    )),
    "{rule:?}"
  );

  let quest: Vec<String> = answer("logic state_machine quest");

  assert!(
    quest
      .last()
      .is_some_and(|line| line.contains("done, at each death, if event.killer == actor; did not hold at tick")),
    "{quest:?}"
  );
  assert_eq!(
    answer(&format!("action emit_event death subject={player} killer=7")),
    ["Action emit_event is done"]
  );
  assert_eq!(answer("facts list mourned"), ["mourned  true, by default false"]);
  assert_eq!(
    answer("logic events d")[..2],
    [
      "death           the game's own, fields 'subject' (object), 'killer' (?object)",
      "hit_refused     the game's own, fields 'subject' (object), 'attacker' (object), 'amount' (number), 'bone' (?text), \
       'handler' (text); nothing waits for it",
    ]
  );
  assert_eq!(
    answer("logic events told"),
    ["told  emitted by actions and scripts, fields 'subject' (?object), 'teller' (object)"]
  );

  for delay in [3600, 7200] {
    assert_eq!(
      answer(&format!(
        "action emit_event told teller=actor subject=actor delay={delay}"
      )),
      ["Action emit_event is done"]
    );
  }

  let told: Vec<String> = answer("logic events told");

  assert!(
    told[0].contains("'teller' (object); 2 to be told, the next in 3600.0 s"),
    "{told:?}"
  );
  assert_eq!(
    answer("action cancel_event told subject=actor"),
    ["Action cancel_event is done"]
  );
  assert!(!answer("logic events told")[0].contains("to be told"));
  assert_eq!(
    answer("logic stats"),
    [
      "Since the start or load: triggered 5, evaluated 5, fired 2",
      "mourning            triggered 2, evaluated 2, fired 1",
      "quest open -> done  triggered 2, evaluated 2, fired 0",
      "hear                triggered 1, evaluated 1, fired 1",
    ]
  );
  assert_eq!(
    answer("logic rule morning"),
    ["no definition declares a rule 'morning'; did you mean 'mourning'?"]
  );
}

#[test]
fn shows_and_moves_a_state_machine_for_each_of_its_subjects() {
  let GameDefinitions {
    facts,
    rules,
    state_machines,
    ..
  } = read_definitions(
    "\
[fact.locked]

[state_machine.door]
initial = shut
subject = true
states.shut.transitions.open = { if = not fact.locked and param.subject == actor, to = open }
states.open.final = true

[rule.start]
on = death
do = start_state_machine(door, object = event.subject)
",
  );
  let mut game: GameState = state();
  let player: u64 = game.world.player.get_raw();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.world_rules = rules;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> Vec<String> { wait_line(&mut console.ask(line)).lines };

  assert_eq!(answer("logic state_machines"), ["door  runs for 0 subjects"]);
  assert_eq!(
    answer("action enter_state door"),
    ["Not taken: state machine 'door' runs for a subject: give the id of the object"]
  );
  assert_eq!(answer("action enter_state door shut 7"), ["Action enter_state is done"]);
  assert_eq!(answer("action enter_state door open 3"), ["Action enter_state is done"]);

  let list: Vec<String> = answer("logic state_machines");

  assert!(list[0].starts_with("door of 7 stalker_7  in shut for "), "{list:?}");
  assert_eq!(list[1], "door of 3 stalker_3  finished in open");
  assert_eq!(answer("logic state_machine door")[0], "door: runs for 2 subjects");

  let shown: Vec<String> = answer("logic state_machine door 7");

  assert!(shown[0].starts_with("door of 7 stalker_7: in shut for "), "{shown:?}");
  assert_eq!(
    shown.last().map(String::as_str),
    Some(
      format!("> open: shut -> open, if not fact.locked and param.subject == actor; param.subject == actor reads 7 and {player}")
        .as_str()
    )
  );
  assert!(answer("logic trace door")[0].ends_with(": door of 3 stalker_3 starts in open, asked for"));
  assert!(
    answer("logic stats door")
      .iter()
      .any(|line| line.contains("door of 7 stalker_7 shut -> open"))
  );
}

/// Each waits for five ticks. The one that ran last is counted, whichever clock a transition waits by.
#[test]
fn tells_how_long_a_transition_waits_on_either_clock() {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_definitions(
    "\
[fact.met]

[state_machine.meeting]
initial = waiting
autostart = true
states.waiting.transitions.a = { after = 0.05, if = fact.met, to = done }
states.waiting.transitions.b = { after_game = 0.5, if = fact.met, to = done }
states.waiting.transitions.c = { every = 0.05, if = fact.met, to = done }
states.waiting.transitions.d = { every_game = 0.5, if = fact.met, to = done }
states.done.final = true
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut stepper: LoopStepper<GameState> = LoopStepper::new(Duration::from_millis(10), game);

  for (steps, due) in [
    (3, [Some(30), Some(30), Some(30), Some(30)]),
    (2, [Some(10), Some(10), Some(10), Some(10)]),
    (1, [None, None, Some(50), Some(50)]),
  ] {
    for _ in 0..steps {
      stepper.step([]).expect("a step");
    }

    let state_machines = &stepper.get_state().static_data.state_machines;
    let (state_machine, declared) = state_machines.iter().next().expect("a state machine");
    let id: StateMachineInstanceId = StateMachineInstanceId {
      state_machine,
      subject: None,
      number: None,
    };
    let read: Vec<Option<u64>> = GameStateMachineReading::read(&stepper, id, declared)
      .transitions
      .iter()
      .map(|transition| transition.due_in_s.map(|time| (time * 1_000.0).round() as u64))
      .collect();

    assert_eq!(read, due);
  }
}

#[test]
fn lists_quests_apart_from_what_else_is_in_a_state_and_moves_one_until_it_ends() {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_definitions(
    "\
[fact.asked]

[quest.fetch]
starts.asked = { if = fact.asked, to = search }

[quest.fetch.states]
search.transitions.found = { on = item_added, to = done }

[quest.rescue]
rewards.money = 30
starts.asked = { if = fact.asked and not fact.asked, to = done }

[state_machine.alarm]
initial = quiet
autostart = true
states.quiet.final = true
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> Vec<String> { wait_line(&mut console.ask(line)).lines };

  answer("action set_fact asked");
  answer("action enter_state fetch search");

  // How long a quest is in a state depends on when the line is run.
  let quests: Vec<String> = answer("logic quests");

  assert!(quests[0].starts_with("fetch   in search for "), "{quests:?}");
  assert_eq!(quests[1..], ["rescue  waiting to start"]);
  assert_eq!(
    answer("logic state_machines")[1..],
    ["alarm   finished in quiet", "rescue  waiting to start"]
  );
  assert_eq!(answer("logic quests none"), ["None of the 2 declared quests"]);
  assert_eq!(
    answer("action start_state_machine fetch"),
    ["Not taken: quest 'fetch' starts by its own 'starts' alone"]
  );
  assert_eq!(
    answer("action enter_state fetch failed"),
    ["Action enter_state is done"]
  );
  answer("logic quests");
  assert_eq!(
    answer("action enter_state fetch search"),
    ["Not taken: quest 'fetch' has ended in 'failed' and stays so"]
  );
  answer("action set_fact asked false");
  assert_eq!(
    answer("action enter_state fetch waiting"),
    ["Action enter_state is done"]
  );
  assert_eq!(
    answer("logic quests"),
    ["fetch   waiting to start", "rescue  waiting to start"]
  );

  let rescue: Vec<String> = answer("logic state_machine rescue");
  let done: usize = rescue
    .iter()
    .position(|line| line == "state done (final)")
    .expect("the state");

  assert_eq!(rescue[done + 1], "    reward 30 money");

  assert_eq!(
    rescue.last().map(String::as_str),
    Some("    reward 30 money"),
    "{rescue:?}"
  );
  answer("action enter_state rescue done");
  answer("logic quests");
  assert!(answer("logic trace rescue").contains(&String::from("  do reward 30 money: done")));
}

#[test]
fn shows_the_objectives_of_a_quest_what_each_waits_for_and_where_it_leads() {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_definitions(
    "\
[fact.placed]

[fact.guide]
type = object

[quest.place]
starts.at_once = { to = place }

[quest.place.states]
place.objectives.first = { target = object.zat_place, done = { if = fact.placed } }
place.objectives.second = { target = fact.guide, done = { on = item_added } }
place.next = report
report.target = fact.guide
report.transitions.told = { on = death, to = done }
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> Vec<String> { wait_line(&mut console.ask(line)).lines };

  answer("action enter_state place place");
  answer("action set_fact placed");
  answer("action set_fact guide 1");

  let quests: Vec<String> = answer("logic quests");

  assert!(quests[0].ends_with(", 1 of 2 objectives done"), "{quests:?}");

  let quest: Vec<String> = answer("logic state_machine place");

  for line in [
    "    [x] first to object.zat_place, no object now: if fact.placed",
    "    [ ] second to fact.guide, object 1: at each item_added",
    "    to fact.guide, object 1",
    "> next: place -> report, once every objective is done",
  ] {
    assert!(quest.iter().any(|told| told == line), "{line} in {quest:?}");
  }

  let stats: Vec<String> = answer("logic stats place");

  assert!(
    stats.iter().any(|line| line.contains("place place: first")),
    "{stats:?}"
  );

  let trace: Vec<String> = answer("logic trace place");

  assert!(
    trace.iter().any(|line| line.contains("place place: first is done, ")),
    "{trace:?}"
  );
}

#[test]
fn shows_what_the_loadout_of_a_reward_holds_and_how_likely_each_item_is() {
  let definitions: GameDefinitions = read_definitions(
    "\
[entity.bread]
item = bread

[item.bread]
type = consumable
weight = 0.3
cost = 1

[loadout.thanks]
money = 20
items.sure = { item = bread, count = 2 }
items.lucky = { item = bread, count = 3, chance = 0.3 }

[loadout.none]

[fact.asked]

[quest.fetch]
rewards.loadout = thanks
starts.asked = { if = fact.asked, to = done }
starts.at_once = { to = done, rewards.loadout = none }
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  set_inventory(data, &definitions);
  data.facts = definitions.facts;
  data.state_machines = definitions.state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let lines: Vec<String> = wait_line(&mut console.ask("logic state_machine fetch")).lines;
  let rewards: Vec<&str> = lines
    .iter()
    .filter_map(|line| line.trim_start().strip_prefix("reward "))
    .collect();
  let thanks: &str = "loadout thanks (20 money, 2 bread, 3 bread at 30% each)";

  // Of the state `done`, then of each start.
  assert_eq!(rewards, [thanks, thanks, "loadout none (nothing)"]);
}

#[test]
fn names_a_quest_started_with_parameters_by_its_number_and_shows_it_with_its_values() {
  let GameDefinitions {
    facts, state_machines, ..
  } = read_script_definitions(
    "\
[fact.found]

[quest.bring]
parameters = { giver = object, price = integer, time = number }
starts.now = { to = bring }
deadline = { after = param.time, to = failed }
rewards.money = param.price
states.bring.target = param.giver
states.bring.transitions.found = { if = fact.found and param.price > 1, to = done }
",
  );
  let mut game: GameState = state();
  let data = static_data_mut(&mut game);

  data.facts = facts;
  data.state_machines = state_machines;

  let mut console: ServerConsole = ServerConsole::over(game);
  let mut answer = |line: &str| -> ConsoleAnswer { wait_line(&mut console.ask(line)) };

  assert_eq!(
    answer("logic quests").lines,
    ["bring  not started, giver object, price integer, time number"]
  );

  let graph: Vec<String> = answer("logic state_machine bring").lines;

  for line in [
    "    reward money = param.price",
    "  deadline: any state -> failed, param.time s after its start",
  ] {
    assert!(graph.iter().any(|it| it == line), "{graph:#?}");
  }

  assert_eq!(
    answer("action start_quest bring giver=7").lines,
    ["Not taken: quest 'bring' is not started: the quest 'bring' needs 'price' (integer)"]
  );
  answer("action start_quest bring giver=7 price=5 time=3600");
  answer("action start_quest bring giver=7 price=90 time=60");
  assert_eq!(
    answer("logic quests").lines,
    [
      "bring#1  in bring for 0.0 s, giver 7 stalker_7, price 5, time 3600",
      "bring#2  in bring for 0.0 s, giver 7 stalker_7, price 90, time 60",
    ]
  );

  let started: Vec<String> = answer("logic state_machine bring#2").lines;

  for line in [
    "    to param.giver, object 7",
    "    reward 90 money",
    "> deadline: any state -> failed, 60 s after its start; due in 60.0 s",
  ] {
    assert!(started.iter().any(|it| it == line), "{started:#?}");
  }

  assert_eq!(answer("logic state_machine bring#3").lines, ["no quest 'bring#3' runs"]);
  let trace: Vec<String> = answer("logic trace bring#1").lines;

  assert!(
    trace[0]
      .ends_with(": bring#1 waiting -> bring, asked for, param.giver 7 stalker_7, param.price 5, param.time 3600"),
    "{trace:?}"
  );
}
