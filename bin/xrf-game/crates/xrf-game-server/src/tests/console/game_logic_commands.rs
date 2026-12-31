use xrf_game_console::ConsoleAnswer;
use xrf_game_expression::{ExpressionRole, ExpressionRoleEntity, ExpressionRoles};
use xrf_game_objects::ObjectId;
use xrf_game_state::fixtures::definition_fixtures::read_definitions;
use xrf_game_state::fixtures::fixture_states::{state, static_data_mut};
use xrf_game_state::{GameDefinitions, GameState};

use crate::fixtures::fixture_server::wait_line;
use crate::read::logic::game_logic_text::GameLogicText;
use crate::tests::fixtures::ServerConsole;

#[test]
fn lists_the_world_s_rules_and_shows_why_each_fired() {
  let GameDefinitions { facts, rules, .. } = read_definitions(
    "\
[fact.guide]
type = entity

[fact.robbed]

[rule.guide_cured]
if = robbed or guide != none
once = true
do.1 = { action = set_fact, fact = robbed, value = false }
do.2 = { action = set_health, entity = guide, health = 1 }

[rule.mourning]
when.event = death
do.1 = { action = set_fact, fact = robbed }

[rule.night]
when.every = 86400
if = robbed
do.1 = { action = set_fact, fact = robbed }

[rule.searching]
when.changed = guide
if = health(guide) < 0.5
do.1 = { action = set_fact, fact = robbed }

[rule.widowed]
if = robbed and not is_alive(guide)
do.1 = { action = set_fact, fact = robbed }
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
      "  if robbed: true, reads true",
      "  if guide != none: false, reads none",
      "  do action = set_fact, fact = robbed, value = false: done",
      "  do action = set_health, entity = guide, health = 1: not done, the entity it names is not there",
    ]
  );
  assert_eq!(
    answer("logic rules").lines,
    [
      format!(
        "guide_cured  when guide or robbed changes, if robbed or guide != none; once, spent; fired at {}",
        tick.to_lowercase()
      ),
      String::from("mourning     at each death"),
      String::from("night        every 86400 s, if robbed"),
      String::from("searching    at each change of guide, if health(guide) < 0.5"),
      String::from("widowed      when guide or robbed or who is alive changes, if robbed and not is_alive(guide)"),
    ]
  );

  // Nothing clears the fact now that the first rule has run its once.
  assert_eq!(answer("action set_fact robbed").lines, ["Action set_fact is done"]);
  assert_eq!(
    answer("logic rule widowed").lines[1..3],
    [
      "  do action = set_fact, fact = robbed",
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
transitions.failed = { when.event = death, if = subject == actor, to = failed }
states.offered.enter.1 = { action = set_fact, fact = met, value = false }
states.offered.transitions.quest_done = { if = met, to = quest_done }
states.quest_done.final = true
states.quest_done.enter.1 = { action = start_state_machine, state_machine = quest.spare }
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
  assert_eq!(
    answer("logic enter_state quest").lines,
    ["State machine 'quest' enters its initial state"]
  );

  let list: Vec<String> = answer("logic state_machines").lines;

  assert!(list[0].starts_with("quest        in offered for "), "{list:?}");
  assert_eq!(list[1], "quest.spare  not started");

  assert_eq!(
    answer("logic state_machine quest").lines[1..],
    [
      "starts quest.spare",
      "state failed (final)",
      "state offered (initial)",
      "    do action = set_fact, fact = met, value = false",
      "state quest_done (final)",
      "    do action = start_state_machine, state_machine = quest.spare",
      "> quest_done: offered -> quest_done, if met; met reads false",
      "> failed: any state -> failed, at each death, if subject == actor",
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
      "  if met: true, reads true",
      "  do action = start_state_machine, state_machine = quest.spare: done",
    ]
  );
  assert_eq!(
    answer("logic state_machine qest").lines,
    ["no definition declares a state machine 'qest'; did you mean 'quest'?"]
  );
  assert_eq!(
    answer("logic enter_state quest gone").lines,
    ["Not taken: state machine 'quest' has no state 'gone', only failed, offered, quest_done"]
  );
}

#[test]
fn names_everyone_an_event_concerns() {
  let game: GameState = state();
  // The last is gone from the game since.
  let death: ExpressionRoles = [("subject", 7), ("killer", 3), ("item", 9000)]
    .into_iter()
    .map(|(role, index)| ExpressionRoleEntity {
      role: ExpressionRole::new(role),
      entity: ObjectId::of_index(index),
    })
    .collect();

  assert_eq!(
    GameLogicText::describe_roles(&death, &game),
    " of 7 stalker_7, killer 3 stalker_3, item 9000"
  );
  assert_eq!(GameLogicText::describe_roles(&ExpressionRoles::default(), &game), "");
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
roles = subject, teller

[rule.mourning]
when.event = death
if = not subject != actor and killer != none
do.1 = { action = set_fact, fact = mourned }
do.2 = { action = emit_event, event = told, roles.teller = actor }

[rule.hear]
when.event = told
do.1 = { action = set_fact, fact = mourned }

[state_machine.quest]
initial = open
autostart = true
states.open.transitions.done = { when.event = death, if = killer == actor, to = done }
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
    answer("action emit_event hit"),
    ["Not taken: no rule or state machine waits for 'hit'"]
  );
  assert_eq!(
    answer("action emit_event weapon_fired 7 3"),
    ["'7' does not read: write name=value"]
  );
  assert_eq!(
    answer("action emit_event weapon_fired subject=7 killer=3"),
    ["Not taken: the event 'weapon_fired' has no role 'killer': its roles are 'subject'"]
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
    ["Not taken: parameter 'roles.subject': the game has no object 90000"]
  );
  assert_eq!(
    answer("action emit_event death subject=7"),
    ["Action emit_event is done"]
  );

  let rule: Vec<String> = answer("logic rule mourning");

  assert_eq!(
    rule[..4],
    [
      "mourning: at each death, if not subject != actor and killer != none",
      "  do action = set_fact, fact = mourned",
      "  do action = emit_event, event = told, roles.teller = actor",
      "  triggered 1, evaluated 1, fired 0 since the start or load",
    ]
  );
  assert!(rule[4].starts_with("  did not hold at tick "), "{rule:?}");
  assert!(
    rule[4].ends_with(&format!(
      ", death of 7 stalker_7: not subject != actor reads 7 and {player}, killer != none reads none"
    )),
    "{rule:?}"
  );

  let quest: Vec<String> = answer("logic state_machine quest");

  assert!(
    quest
      .last()
      .is_some_and(|line| line.contains("done, at each death, if killer == actor; did not hold at tick")),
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
      "death           the game's own, roles 'subject', 'killer'",
      "item_added      the game's own, roles 'subject', 'item'; nothing waits for it",
    ]
  );
  assert_eq!(
    answer("logic events told"),
    ["told  emitted by actions, roles 'subject', 'teller'"]
  );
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
states.shut.transitions.open = { if = not locked and subject == actor, to = open }
states.open.final = true

[rule.start]
when.event = death
do.1 = { action = start_state_machine, state_machine = door, entity = subject }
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
    answer("logic enter_state door"),
    ["Not taken: state machine 'door' runs for a subject: give the id of the object"]
  );
  assert_eq!(
    answer("logic enter_state door shut 7"),
    ["State machine 'door' of 7 enters 'shut'"]
  );
  assert_eq!(
    answer("logic enter_state door open 3"),
    ["State machine 'door' of 3 enters 'open'"]
  );

  let list: Vec<String> = answer("logic state_machines");

  assert!(list[0].starts_with("door of 7 stalker_7  in shut for "), "{list:?}");
  assert_eq!(list[1], "door of 3 stalker_3  finished in open");
  assert_eq!(answer("logic state_machine door")[0], "door: runs for 2 subjects");

  let shown: Vec<String> = answer("logic state_machine door 7");

  assert!(shown[0].starts_with("door of 7 stalker_7: in shut for "), "{shown:?}");
  assert_eq!(
    shown.last().map(String::as_str),
    Some(
      format!("> open: shut -> open, if not locked and subject == actor; subject == actor reads 7 and {player}")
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
