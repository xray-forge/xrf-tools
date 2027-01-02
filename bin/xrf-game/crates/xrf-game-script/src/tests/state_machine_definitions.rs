//! State machines read from definitions: what is refused, what is warned of and what each trigger wakes.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_objects::ObjectId;

use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::declared::state_machine_graph_checks::StateMachineGraphChecks;
use crate::logic::state_machine::declared::transition_id::TransitionId;
use crate::logic::state_machine::run::transition_instance_id::TransitionInstanceId;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;
use crate::logic::trace::logic_id::LogicId;
use crate::logic::wake::world_read::WorldRead;

/// Reads the state machines and rules of `text` beside the facts `met` and `opened`, and returns the state machines
/// with a line for each issue.
pub(crate) fn read(text: &str) -> (StateMachineDefinitions, Vec<String>) {
  read_patched(text, "")
}

/// Reads as [`read`] does, with a mod's file of `patch` over it.
pub(crate) fn read_patched(text: &str, patch: &str) -> (StateMachineDefinitions, Vec<String>) {
  let layers: [DefinitionLayer; 2] =
    [format!("[fact.met]\n[fact.opened]\n{text}"), String::from(patch)].map(|text| DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("story.ltx"),
        bytes: text.into_bytes(),
      }],
    });
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<FactDefinition>()
      .with::<EventDefinition>()
      .with::<StateMachineDefinition>()
      .with::<QuestDefinition>()
      .with::<RuleDefinition>(),
    &layers,
  );
  let facts: FactDefinitions = FactDefinitions::read(&mut loader);
  let events: EventDefinitions = EventDefinitions::read(&mut loader);
  let state_machines: StateMachineDefinitions = StateMachineDefinitions::read(&mut loader, &facts, &events);
  let rules: RuleDefinitions = RuleDefinitions::read(&mut loader, &facts, &events, &state_machines);

  StateMachineGraphChecks {
    state_machines: &state_machines,
    rules: &rules,
  }
  .check(&mut loader);

  let issues: Vec<String> = loader.finish().iter().map(|issue| issue.describe()).collect();

  (state_machines, issues)
}

/// Returns the only issue of a door with `fields`, without its place.
fn read_issue(fields: &str) -> String {
  let (_, mut issues) = read(&format!(
    "[state_machine.door]\nautostart = true\ninitial = shut\nstates.open.final = true\n{fields}\n"
  ));

  assert_eq!(issues.len(), 1, "{issues:?}");

  issues.remove(0)
}

#[test]
fn reads_a_state_machine_with_nested_names_and_wakes_its_transitions_by_what_they_read() {
  let (state_machines, issues) = read(
    "\
[state_machine.jup.door]
initial = shut
autostart = true
transitions.shut = { on = death, if = event.subject == actor, to = shut }
states.shut.transitions.unlocked = { if = fact.opened, to = open }
states.shut.transitions.timeout = { after = 5, to = open }
states.open.final = true

[state_machine.jup.guard]
initial = calm
autostart = true
states.calm.transitions.door_open = { if = in_state(jup.door, open), to = angry }
states.calm.transitions.intruder = { if = in_volume(actor, Jup_Yard) and is_alive(actor), to = angry }
states.angry.final = true
",
  );

  assert!(issues.is_empty(), "{issues:?}");

  let list = |numbers: &[_]| -> Vec<String> {
    numbers
      .iter()
      .filter_map(|number| state_machines.find_transition(*number))
      .map(|(id, transition)| {
        format!(
          "{} {:?} -> {}",
          state_machines.get(id).expect("a state machine").name,
          transition.from.as_deref(),
          transition.to
        )
      })
      .collect()
  };

  assert_eq!(
    list(state_machines.list_by_read(&WorldRead::of_state_machine("jup.door"))),
    ["jup.guard Some(\"calm\") -> angry"]
  );
  assert_eq!(
    list(state_machines.list_by_event(EventDefinitions::default().find("death").expect("the game's own"))),
    ["jup.door None -> shut"]
  );
  // A level's names may be written in any case.
  assert_eq!(
    list(state_machines.list_by_read(&WorldRead::of_volume("jup_yard"))),
    ["jup.guard Some(\"calm\") -> angry"]
  );
}

#[test]
fn refuses_what_would_never_run_as_written() {
  for (fields, issue) in [
    (
      "states.shut.transitions.opem = { if = fact.met, to = opem }",
      "the state machine has no state 'opem'; did you mean 'open'?",
    ),
    (
      "states.shut.transitions.open = { if = chance(0.5), to = open }",
      "is evaluated only once, as its 'if' reads nothing that changes",
    ),
    (
      "states.shut.transitions.open = { if = fact.met and health(actor) < 0.5, to = open }",
      "may miss what it waits for, as nothing tells when 'health' changes",
    ),
    (
      "states.shut.transitions.open = { after = 1, every = 2, to = open }",
      "waits for more than one thing: write one of 'on', 'changed', 'after', 'after_game', 'every' and \
       'every_game'",
    ),
    (
      "states.shut.transitions.open = { if = fact.met and is_alive(param.subject), to = open }",
      "names 'param.subject', which only a state machine with 'subject = true' has",
    ),
    (
      "states.shut.transitions.open = { if = fact.met, to = open }\nstates.open.transitions.shut = { if = fact.met, to = shut }",
      "leaves a final state, which nothing does",
    ),
    (
      "states.shut.transitions.open = { if = fact.met, to = open }\nstates.shut.transitions.ajar.to = ajar\n\
       states.ajar.transitions.shut.to = shut",
      "goes round for ever, a state each tick, as nothing waits in 'ajar', 'shut'",
    ),
  ] {
    let found: String = read_issue(fields);

    assert!(found.contains(issue), "{fields}: {found}");
  }
}

#[test]
fn warns_of_a_state_nothing_reaches_or_leaves_and_of_a_state_machine_nothing_starts() {
  assert!(
    read_issue(
      "states.shut.transitions.open = { if = fact.met, to = open }\nstates.lost.transitions.open = { if = fact.met, to = open }"
    )
    .contains("has a state 'lost' that nothing leads to")
  );
  assert!(
    read_issue(
      "states.shut.transitions.stuck = { if = fact.met, to = stuck }\nstates.shut.transitions.open = { if = fact.opened, to = open }\n\
       states.stuck.enter = set_fact(met)"
    )
    .contains("never leaves its state 'stuck'")
  );
  assert!(
    read_issue("states.shut.transitions.open.to = open\nstates.shut.transitions.met = { if = fact.met, to = open }")
      .contains("never takes 'states.shut.transitions.met'")
  );
  assert!(
    read_issue(
      "states.shut.transitions.late = { after = 5, to = open }\n\
       states.shut.transitions.soon = { after = 1, to = open }"
    )
    .contains("never takes 'states.shut.transitions.late'")
  );

  // An action of a rule enters `jammed`, and only from there `forced` is reached.
  let (_, issues) = read(
    "[state_machine.door]\nautostart = true\ninitial = shut\nstates.shut.transitions.open = { if = fact.met, to = open }\n\
     states.open.final = true\nstates.forced.final = true\n\
     states.jammed.transitions.forced = { if = fact.opened, to = forced }\n\
     [rule.jam]\nif = fact.met\ndo = enter_state(door, jammed)\n",
  );

  assert!(issues.is_empty(), "{issues:?}");

  // A shared transition of a higher priority is taken before the state's own, which alone leads to `lost`.
  let (_, issues) = read(
    "[state_machine.door]\nautostart = true\ninitial = shut\ntransitions.open = { to = open, priority = 5 }\n\
     states.open.final = true\nstates.lost.final = true\nstates.shut.transitions.lost = { if = fact.met, to = lost }\n",
  );

  assert_eq!(issues.len(), 2, "{issues:?}");
  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("a state 'lost' that nothing leads to")),
    "{issues:?}"
  );
  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("never takes 'states.shut.transitions.lost'")),
    "{issues:?}"
  );

  let door = "initial = shut\nstates.shut.final = true\n";
  let (_, issues) = read(&format!(
    "[state_machine.left]\n{door}[state_machine.started]\n{door}[rule.starts]\nif = fact.met\ndo = \
     start_state_machine(started)\n"
  ));

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("state_machine.left") && issues[0].contains("never starts"),
    "{issues:?}"
  );

  let (_, issues) = read(
    "[state_machine.again]\ninitial = done\nstates.done.final = true\nstates.done.enter = \
     start_state_machine(again)\n",
  );

  assert_eq!(issues.len(), 1, "one that only starts itself: {issues:?}");

  let (_, issues) = read(&format!(
    "[state_machine.started]\n{door}[rule.starts]\nif = lost\ndo = \
     start_state_machine(started)\n"
  ));

  assert_eq!(issues.len(), 1, "only the refused rule, which starts it: {issues:?}");
}

#[test]
fn accepts_a_branch_by_a_chance_and_refuses_a_state_another_state_machine_does_not_have() {
  let (_, issues) = read(
    "\
[state_machine.coin]
initial = thrown
autostart = true
states.thrown.transitions.heads = { if = chance(0.5), to = heads }
states.thrown.transitions.tails = { to = tails }
states.heads.final = true
states.tails.final = true

[rule.won]
if = in_state(coin, head)
do = set_fact(met)
",
  );

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("asks for the state 'head', which 'coin' does not have; did you mean 'heads'?"),
    "{issues:?}"
  );
}

#[test]
fn tries_transitions_in_the_order_written_with_those_of_a_higher_priority_first() {
  let (state_machines, issues) = read(
    "\
[state_machine.siege]
initial = wave
autostart = true
transitions.quit = { if = fact.met, to = lost }
transitions.killed = { on = death, if = event.subject == actor, to = lost, priority = 2 }
states.wave.transitions.won = { if = fact.opened, to = won }
states.wave.transitions.timeout = { after = 8, to = lost }
states.wave.transitions.betrayed = { if = fact.met, to = lost, priority = 1 }
states.won.final = true
states.lost.final = true
",
  );
  let siege = state_machines.find("siege").expect("a state machine");
  let names: Vec<&str> = state_machines
    .iter_transitions(siege)
    .map(|(_, transition)| transition.name.as_str())
    .collect();

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(names, ["killed", "betrayed", "won", "timeout", "quit"]);

  let (_, issues) = read("[state_machine.a]\ninitial = b\nstates.b.transitions.1.to = b\n");

  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("states.b.transitions.1: is a part under a name of its own, which is no number")),
    "{issues:?}"
  );
}

#[test]
fn refuses_an_action_that_enters_a_state_the_state_machine_does_not_have() {
  let ask = |state: &str| {
    format!(
      "[state_machine.door]\ninitial = shut\nstates.shut.final = true\n[rule.start]\nif = fact.met\ndo = \
       enter_state(door, {state})\n"
    )
  };

  assert_eq!(read(&ask("shut")).1, Vec::<String>::new());

  let (_, issues) = read(&ask("shutt"));

  assert!(
    issues
      .iter()
      .any(|issue| issue.contains("'shutt', which 'door' does not have; did you mean 'shut'?")),
    "{issues:?}"
  );
}

#[test]
fn holds_one_that_runs_for_a_subject_to_naming_it() {
  const DOOR: &str = "\
[state_machine.door]
initial = shut
subject = true
states.shut.enter = stagger(param.subject)
states.shut.transitions.open = { if = is_alive(param.subject) and fact.met, to = open }
states.open.final = true
";
  let start: &str = "[rule.start]\nif = fact.met\ndo = start_state_machine(door, object = actor)\n";
  let ask = |condition: &str| format!("{DOOR}{start}[rule.ask]\nif = {condition}\ndo = set_fact(met)\n");

  for sound in [format!("{DOOR}{start}"), ask("in_state(actor, door, open)")] {
    assert_eq!(read(&sound).1, Vec::<String>::new());
  }

  for (text, issue) in [
    (
      DOOR.replace("subject = true", "subject = true\nautostart = true"),
      "names no subject to start for: start it by the action 'start_state_machine' with an 'object'",
    ),
    (
      DOOR.replace("stagger(param.subject)", "stagger(event.killer)"),
      "states.shut.enter.1.object: 'event.killer' is known only to what waits for 'death'",
    ),
    (
      String::from(DOOR),
      "never starts: start it by the action 'start_state_machine' with an 'object'",
    ),
    (
      format!("{DOOR}{}", start.replace(", object = actor", "")),
      "names 'door', which runs for a subject: write the 'object' it runs for",
    ),
    (
      format!(
        "{}{start}",
        DOOR.replace("subject = true\n", "").replace("param.subject", "actor")
      ),
      "names 'door' for an object, and it runs for none: leave 'object' out",
    ),
    (
      ask("in_state(door, open)"),
      "asks for the state of 'door', which runs for a subject: name the object first, as in in_state(fact.<name>, door, open)",
    ),
    (
      ask("in_state(nobody, door, open)"),
      "'nobody' is a name, which reads nothing",
    ),
  ] {
    let (_, issues) = read(&text);

    assert!(issues.iter().any(|found| found.contains(issue)), "{issue}: {issues:?}");
  }
}

#[test]
fn draws_apart_for_each_subject_and_each_event_of_a_tick() {
  let of_number = |subject: Option<u32>, number: Option<u32>, event: Option<u64>| {
    LogicId::Transition(TransitionInstanceId {
      transition: TransitionId(3),
      subject: subject.map(ObjectId::of_index),
      number,
    })
    .get_draw_address(9, event)
  };
  let of = |subject: Option<u32>, event: Option<u64>| of_number(subject, None, event);
  let addresses = [
    of(None, None),
    of(Some(0), None),
    of(Some(1), None),
    of(Some(1), Some(0)),
    of(Some(1), Some(1)),
    of_number(None, Some(1), None),
    of_number(None, Some(2), None),
    of_number(None, Some(2), Some(0)),
  ];

  for (index, address) in addresses.iter().enumerate() {
    assert!(!addresses[index + 1..].contains(address), "{address:?}");
  }
}
