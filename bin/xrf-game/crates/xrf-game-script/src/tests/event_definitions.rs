//! Events read from definitions: what is refused, what an action may emit and what is warned of.

use std::time::Duration;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_expression::ExpressionFields;
use xrf_game_facts::{FactDefinition, FactDefinitions};

use xrf_game_serialization::{StateEncoder, StateKeys, StateReadMode, StateReader, StateSerialize};

use crate::event::declaration::event_checks::EventChecks;
use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::declaration::event_id::EventId;
use crate::event::emitted_event::EmittedEvent;
use crate::logic::logic_definitions::LogicDefinitions;
use crate::logic::quest::written::quest_definition::QuestDefinition;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::state_machine::written::state_machine_definition::StateMachineDefinition;

/// Event with a rule that emits it and one that waits for it.
const SIGNAL: &str = "\
[event.jup.signal]
fields = { subject = ?object, scanner = ?object }

[rule.send]
on = death
do = emit_event(jup.signal, subject = event.killer, scanner = event.subject)

[rule.receive]
on = jup.signal
if = event.scanner != actor and event.subject == actor
do = set_fact(met)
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
      .with::<QuestDefinition>()
      .with::<RuleDefinition>(),
    &layers,
  );
  let facts: FactDefinitions = FactDefinitions::read(&mut loader);
  let events: EventDefinitions = EventDefinitions::read(&mut loader);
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
fn an_event_is_declared_with_its_fields_emitted_and_waited_for() {
  assert_eq!(read(SIGNAL), Vec::<String>::new());
}

#[test]
fn refuses_an_event_that_nothing_could_name_or_that_is_the_games_own() {
  for (text, issue) in [
    ("[event.death]\n", "[event.death]: is one the game declares itself"),
    (
      "[event.a]\nfields.one = item\n",
      "fields.one: 'item' is no type of a field",
    ),
    (
      "[event.a]\nfields.event = object\n",
      "fields.event: is the name of an argument of the action 'emit_event'",
    ),
    (
      "[event.a]\nfields.fields = object\n",
      "fields.fields: is the name of an argument of the action 'emit_event'",
    ),
    (
      "[event.a]\nfields.delay = number\n",
      "fields.delay: is the name of an argument of the action 'emit_event'",
    ),
    ("[event.a]\nfields.actor = object\n", "fields.actor: is no name"),
    (
      "[event.a]\nfields.subject = number\n",
      "fields.subject: is whom or what the event is about",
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
      "on = jup.signal",
      "on = jup.signa",
      "nothing declares [event.jup.signa]; did you mean 'jup.signal'?",
    ),
    (
      "emit_event(jup.signal",
      "emit_event(hit",
      "emits 'hit', which the game alone tells",
    ),
    (
      "scanner = event.subject",
      "finder = event.subject",
      "the event 'jup.signal' has no field 'finder': its fields are 'subject' (?object), 'scanner' (?object)",
    ),
    (
      "scanner = event.subject",
      "scanner = event.attacker",
      "the event waited for does not tell 'attacker': it has 'event.subject', 'event.killer'",
    ),
    (
      "event.scanner != actor",
      "event.killer != actor",
      "the event waited for does not tell 'killer': it has 'event.subject', 'event.scanner'",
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
      "[event.opened]\n[rule.told]\non = opened\ndo = set_fact(met)\n\
       [state_machine.door]\nautostart = true\ninitial = open\nstates.open.final = true\n\
       states.open.enter = emit_event({event})\n"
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
fn warns_of_a_field_that_what_waits_for_an_event_needs_and_no_action_fills() {
  let issues: Vec<String> = read(&SIGNAL.replacen(", scanner = event.subject", "", 1));

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("never emitted with the field 'scanner', which [rule.receive] asks for"),
    "{issues:?}"
  );

  // A state machine that runs for a subject hears only of its own, though its transition names nobody.
  let issues: Vec<String> = read(
    "[event.woken]\nfields.subject = ?object\n[rule.wake]\non = death\n\
     do = emit_event(woken), start_state_machine(guard, object = event.killer)\n[state_machine.guard]\n\
     subject = true\ninitial = asleep\nstates.asleep.transitions.awake = { on = woken, to = awake }\n\
     states.awake.final = true\n",
  );

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("the field 'subject', which [state_machine.guard] asks for"),
    "{issues:?}"
  );
}

#[test]
fn refuses_rules_that_run_each_other_by_their_events_without_end() {
  const ROUND: &str = "\
[event.ping]
[event.pong]

[rule.starts]
on = death
do = emit_event(ping)

[rule.answers]
on = ping
do = emit_event(pong)

[rule.asks]
on = pong
do = emit_event(ping)
";
  let issues: Vec<String> = read(ROUND);

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("[rule.answers] do: emits events without end")
      && issues[0].contains("the round of 'answers', 'asks'"),
    "{issues:?}"
  );

  for ended in ["on = pong\nif = fact.met", "on = pong\nonce = true"] {
    assert_eq!(
      read(&ROUND.replacen("on = pong", ended, 1)),
      Vec::<String>::new(),
      "{ended}"
    );
  }
}

/// An event that tells a value of each type, with a rule that reads what follows `if` and one that emits what follows
/// the event.
fn typed(condition: &str, given: &str) -> Vec<String> {
  read(&format!(
    "[event.camp.ambush]\nfields = {{ subject = object, strength = number, loud = boolean, place = text, \
     finder = ?object }}\n[rule.send]\non = death\ndo = emit_event(camp.ambush, {given})\n\
     [rule.receive]\non = camp.ambush\nif = {condition}\ndo = set_fact(met)\n"
  ))
}

#[test]
fn a_rule_reads_what_an_event_tells_by_its_types_and_an_action_gives_it_so() {
  const GIVEN: &str = "subject = event.subject, strength = 0.8, loud = true, place = \"bridge\", finder = event.killer";

  assert_eq!(
    typed("event.strength > 0.5 and event.loud and event.finder != none", GIVEN),
    Vec::<String>::new()
  );

  for (condition, written, instead, issue) in [
    ("event.strength", "", "", "'event.strength' is a number: compare it"),
    (
      "event.place == bridge",
      "",
      "",
      "'event.place' is a text, which only a script reads",
    ),
    (
      "event.loud",
      "strength = 0.8",
      "strength = much",
      "cannot give 'strength' of the event 'camp.ambush': 'much' is no number",
    ),
    (
      "event.loud",
      "loud = true",
      "loud = 1",
      "cannot give 'loud' of the event 'camp.ambush'",
    ),
    (
      "event.loud",
      "finder = event.killer",
      "finder = none",
      "'none' is no object: leave the field out",
    ),
    (
      "event.loud",
      "\"bridge\"",
      "bridge",
      "'bridge' is a name, and a text stands here: write '\"bridge\"'",
    ),
    (
      "event.loud",
      "strength = 0.8, ",
      "",
      "the event 'camp.ambush' needs its field 'strength', which is left out",
    ),
  ] {
    let issues: Vec<String> = typed(condition, &GIVEN.replacen(written, instead, 1));

    assert_eq!(issues.len(), 1, "{condition}, {instead}: {issues:?}");
    assert!(issues[0].contains(issue), "{condition}, {instead}: {issues:?}");
  }
}

#[test]
fn a_state_machine_names_a_subject_only_where_it_or_its_event_has_one() {
  let door = |head: &str, transition: &str| -> Vec<String> {
    read(&format!(
      "[event.opened]\n[rule.open]\non = death\ndo = emit_event(opened)\n[rule.hear]\non = opened\ndo = set_fact(met)\n\
       [state_machine.door]\n{head}\n\
       initial = shut\nstates.shut.transitions.open = {{ {transition}, to = open }}\nstates.open.final = true\n"
    ))
  };

  assert_eq!(
    door("autostart = true", "on = death, if = event.subject == actor"),
    Vec::<String>::new()
  );

  let issues: Vec<String> = door("autostart = true", "on = opened, if = param.subject == actor");

  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(
    issues[0].contains("names 'param.subject', which only a state machine with 'subject = true' has"),
    "{issues:?}"
  );
}

#[test]
fn an_action_passes_on_what_an_event_tells_or_a_fact_holds_by_its_type() {
  let alarm = |kind: &str, value: &str| -> Vec<String> {
    read(&format!(
      "[fact.price]\ntype = integer\n[event.alarm]\nfields.told = {kind}\n\
       [rule.send]\non = hit\ndo = emit_event(alarm, told = {value})\n\
       [rule.receive]\non = alarm\ndo = set_fact(met)\n"
    ))
  };

  for (kind, value) in [
    ("object", "event.attacker"),
    ("object", "object.zat_guide"),
    ("number", "event.amount"),
    ("number", "fact.price"),
    ("text", "event.bone"),
    ("boolean", "fact.met"),
  ] {
    assert_eq!(alarm(kind, value), Vec::<String>::new(), "{kind} {value}");
  }

  for (kind, value, issue) in [
    (
      "text",
      "event.amount",
      "'event.amount' is of the type 'number', not 'text'",
    ),
    (
      "object",
      "fact.price",
      "'fact.price' is of the type 'integer', not 'object'",
    ),
    ("number", "price", "'price' is no number"),
    (
      "number",
      "fact.prise",
      "no definition declares a fact 'prise'; did you mean 'fact.price'?",
    ),
  ] {
    let issues: Vec<String> = alarm(kind, value);

    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].contains(issue), "{issues:?}");
  }
}

/// A save from before events told values had the entities in a field `roles`, and no tick.
#[test]
fn an_emitted_event_of_an_older_save_is_read_without_what_it_told() {
  #[derive(StateSerialize)]
  struct Older {
    #[state(required)]
    event: EventId,
    roles: Vec<u64>,
  }

  let events: EventDefinitions = EventDefinitions::default();
  let keys: StateKeys<'_> = StateKeys::default().with(events.get_key_space());
  let event: EventId = events.find("death").expect("the game's own");
  let mut encoder: StateEncoder<'_> = StateEncoder::new(&keys);

  Older { event, roles: vec![7] }.write(&mut encoder);

  let bytes: Vec<u8> = encoder.finish().expect("a save");
  let mut reader: StateReader<'_> = StateReader::new(&bytes, StateReadMode::Tolerant, &keys).expect("a name table");
  let emitted: EmittedEvent = reader.read_whole().expect("an event");

  assert_eq!(
    emitted,
    EmittedEvent {
      event,
      fields: ExpressionFields::default(),
      due: 0,
      delay: Duration::ZERO,
    }
  );
  assert!(events.deliver(&emitted, |_| true).is_err(), "it names nobody that died");
}

#[test]
fn rules_may_run_each_other_for_ever_by_an_event_with_a_delay() {
  let repeated = |delay: &str| {
    read(&format!(
      "[event.ping]\n[rule.starts]\non = death\ndo = emit_event(ping)\n\
       [rule.repeats]\non = ping\ndo = emit_event(ping{delay}), set_fact(met)\n"
    ))
  };

  assert_eq!(repeated(", delay = 5"), Vec::<String>::new());
  assert!(repeated("")[0].contains("emits events without end"));
}

#[test]
fn an_action_cancels_an_event_by_its_name_and_the_subject_it_has() {
  let cancel = |event: &str| {
    read(&format!(
      "[event.timed]\n[event.about]\nfields = {{ subject = object }}\n\
       [rule.sends]\non = death\ndo = emit_event(timed, delay = 5), emit_event(about, subject = event.subject, delay = 5)\n\
       [rule.hears]\non = timed\ndo = set_fact(met)\n[rule.hears_about]\non = about\ndo = set_fact(met)\n\
       [rule.cancels]\non = death\ndo = cancel_event({event})\n"
    ))
  };

  for event in ["timed", "about, subject = event.subject"] {
    assert_eq!(cancel(event), Vec::<String>::new());
  }

  for (event, issue) in [
    ("tined", "nothing declares [event.tined]; did you mean 'timed'?"),
    (
      "death, subject = event.subject",
      "cancels 'death', which the game alone tells",
    ),
    (
      "timed, subject = event.subject",
      "the event 'timed' has no field 'subject'",
    ),
    ("about", "the event 'about' needs its field 'subject'"),
  ] {
    let issues: Vec<String> = cancel(event);

    assert_eq!(issues.len(), 1, "{event}: {issues:?}");
    assert!(issues[0].contains(issue), "{event}: {issues:?}");
  }
}
