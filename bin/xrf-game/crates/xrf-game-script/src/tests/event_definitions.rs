//! Events read from definitions: what is refused, what an action may emit and what is warned of.

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_facts::{FactDefinition, FactDefinitions};

use crate::event::declaration::event_checks::EventChecks;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::logic::logic_definitions::LogicDefinitions;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;

/// Event with a rule that emits it and one that waits for it.
const SIGNAL: &str = "\
[event.jup.signal]
roles = subject, scanner

[rule.send]
when.event = death
do.1 = { action = emit_event, event = jup.signal, roles.subject = killer, roles.scanner = subject }

[rule.receive]
when.event = jup.signal
if = scanner != actor and subject == actor
do.1 = { action = set_fact, fact = met }
";

/// Reads `text` beside the fact `met`, and returns a line for each issue.
fn read(text: &str) -> Vec<String> {
  let layers: [DefinitionLayer; 1] = [DefinitionLayer {
    files: vec![DefinitionSource {
      path: String::from("story.ltx"),
      bytes: format!("[fact.met]\n{text}").into_bytes(),
    }],
  }];
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<FactDefinition>()
      .with::<EventDefinition>()
      .with::<StateMachineDefinition>()
      .with::<RuleDefinition>(),
    &layers,
  );
  let facts: FactDefinitions = FactDefinitions::read(&mut loader);
  let events: EventDefinitions = EventDefinitions::read(&mut loader, &facts);
  let state_machines: StateMachineDefinitions = StateMachineDefinitions::read(&mut loader, &facts, &events);
  let rules: RuleDefinitions = RuleDefinitions::read(&mut loader, &facts, &events, &state_machines);

  EventChecks {
    events: &events,
    logic: LogicDefinitions {
      rules: &rules,
      state_machines: &state_machines,
    },
  }
  .check(&mut loader);
  loader.finish().iter().map(|issue| issue.describe()).collect()
}

#[test]
fn an_event_is_declared_with_its_roles_emitted_and_waited_for() {
  assert_eq!(read(SIGNAL), Vec::<String>::new());
}

#[test]
fn refuses_an_event_that_nothing_could_name_or_that_is_the_games_own() {
  for (text, issue) in [
    ("[event.death]\n", "[event.death]: is one the game declares itself"),
    ("[event.a]\nroles = met\n", "roles: 'met' is the name of a fact"),
    ("[event.a]\nroles = one, one\n", "roles: names 'one' twice"),
    (
      "[event.a]\nroles = event\n",
      "roles: 'event' is the name of an argument of the action 'emit_event'",
    ),
    (
      "[event.a]\nroles = roles\n",
      "roles: 'roles' is the name of an argument of the action 'emit_event'",
    ),
    ("[event.a]\nroles = actor\n", "roles: 'actor' is no name"),
    ("[event.a]\nroles = one.two\n", "roles: 'one.two' is no name"),
    (
      "[fact.killer]\n",
      "[fact.killer]: has the name by which conditions name an entity",
    ),
  ] {
    let issues: Vec<String> = read(text);

    assert_eq!(issues.len(), 1, "{text}: {issues:?}");
    assert!(issues[0].contains(issue), "{text}: {issues:?}");
  }
}

#[test]
fn refuses_an_action_or_a_wait_that_the_event_does_not_fit() {
  for (written, instead, issue) in [
    (
      "when.event = jup.signal",
      "when.event = jup.signa",
      "nothing declares [event.jup.signa]; did you mean 'jup.signal'?",
    ),
    (
      "event = jup.signal, roles.subject",
      "event = hit, roles.subject",
      "emits 'hit', which the game alone tells",
    ),
    (
      "roles.scanner = subject",
      "roles.finder = subject",
      "the event 'jup.signal' has no role 'finder': its roles are 'subject', 'scanner'",
    ),
    (
      "roles.scanner = subject",
      "roles.scanner = attacker",
      "names 'attacker', which only what waits for 'hit' or 'hit_refused' has",
    ),
    (
      "scanner != actor",
      "killer != actor",
      "names 'killer', which only what waits for 'death' has",
    ),
  ] {
    assert!(SIGNAL.contains(written), "{written}");

    let issues: Vec<String> = read(&SIGNAL.replacen(written, instead, 1));

    assert_eq!(issues.len(), 1, "{instead}: {issues:?}");
    assert!(issues[0].contains(issue), "{instead}: {issues:?}");
  }
}

#[test]
fn a_state_emits_events_as_it_is_entered_and_only_those_it_can() {
  let door = |event: &str| -> Vec<String> {
    read(&format!(
      "[event.opened]\n[rule.told]\nwhen.event = opened\ndo.1 = {{ action = set_fact, fact = met }}\n\
       [state_machine.door]\nautostart = true\ninitial = open\nstates.open.final = true\n\
       states.open.enter.1 = {{ action = emit_event, event = {event} }}\n"
    ))
  };

  assert_eq!(door("opened"), Vec::<String>::new());

  let issues: Vec<String> = door("death");

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].contains("states.open.enter: emits 'death'"), "{issues:?}");
}

#[test]
fn warns_of_an_event_nothing_emits_or_waits_for() {
  let issues: Vec<String> = read("[event.lost]\n");

  assert_eq!(issues.len(), 2, "{issues:?}");
  assert!(issues[0].contains("[event.lost]: is never emitted"), "{issues:?}");
  assert!(issues[1].contains("[event.lost]: wakes nothing"), "{issues:?}");
}

#[test]
fn warns_of_a_role_that_what_waits_for_an_event_needs_and_no_action_fills() {
  let issues: Vec<String> = read(&SIGNAL.replacen(", roles.scanner = subject", "", 1));

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("never emitted with the role 'scanner', which [rule.receive] asks for"),
    "{issues:?}"
  );

  // A state machine that runs for a subject hears only of its own, though its transition names nobody.
  let issues: Vec<String> = read(
    "[event.woken]\nroles = subject\n[rule.wake]\nwhen.event = death\ndo.1 = { action = emit_event, event = woken }\n\
     do.2 = { action = start_state_machine, state_machine = guard, entity = killer }\n[state_machine.guard]\n\
     subject = true\ninitial = asleep\nstates.asleep.transitions.awake = { when.event = woken, to = awake }\n\
     states.awake.final = true\n",
  );

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("the role 'subject', which [state_machine.guard] asks for"),
    "{issues:?}"
  );
}

#[test]
fn refuses_rules_that_run_each_other_by_their_events_without_end() {
  const ROUND: &str = "\
[event.ping]
[event.pong]

[rule.starts]
when.event = death
do.1 = { action = emit_event, event = ping }

[rule.answers]
when.event = ping
do.1 = { action = emit_event, event = pong }

[rule.asks]
when.event = pong
do.1 = { action = emit_event, event = ping }
";
  let issues: Vec<String> = read(ROUND);

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("[rule.answers] do: emits events without end")
      && issues[0].contains("the round of 'answers', 'asks'"),
    "{issues:?}"
  );

  for ended in ["when.event = pong\nif = met", "when.event = pong\nonce = true"] {
    assert_eq!(
      read(&ROUND.replacen("when.event = pong", ended, 1)),
      Vec::<String>::new(),
      "{ended}"
    );
  }
}
