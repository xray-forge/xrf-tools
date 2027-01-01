//! Rules read from definitions: what each trigger wakes, what is refused and what the log is told of.

use std::sync::Arc;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_expression::ExpressionRoles;
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_text::ValueRows;

use crate::event::declaration::event_definition::EventDefinition;
use crate::event::declaration::event_definitions::EventDefinitions;
use crate::event::event_error::EventError;
use crate::function::action::game_action_error::GameActionError;
use crate::logic::rule::rule_definition::RuleDefinition;
use crate::logic::rule::rule_definitions::RuleDefinitions;
use crate::logic::rule::rule_trigger::RuleTrigger;
use crate::logic::state_machine::declared::state_machine_definitions::StateMachineDefinitions;
use crate::logic::trace::logic_action_outcome::LogicActionOutcome;
use crate::logic::trace::logic_cause::LogicCause;
use crate::logic::trace::logic_firing::LogicFiring;
use crate::logic::trace::logic_source::LogicSource;
use crate::logic::trace::logic_trace::LogicTrace;
use crate::logic::wake::world_read::WorldRead;

const FACTS: &str = "\
[fact.brought]
type = integer

[fact.guide]
type = entity

[fact.robbed]
";

/// Reads the facts of the tests and one rule of `fields`, and returns the rules with a line for each issue.
fn read(fields: &str) -> (RuleDefinitions, Vec<String>) {
  read_patched(fields, "")
}

/// Reads as [`read`] does, with a mod's file of `patch` over it.
fn read_patched(fields: &str, patch: &str) -> (RuleDefinitions, Vec<String>) {
  let layers: [DefinitionLayer; 2] =
    [format!("{FACTS}\n[rule.test]\n{fields}\n"), String::from(patch)].map(|text| DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("rules.ltx"),
        bytes: text.into_bytes(),
      }],
    });
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<FactDefinition>()
      .with::<EventDefinition>()
      .with::<RuleDefinition>(),
    &layers,
  );
  let facts: FactDefinitions = FactDefinitions::read(&mut loader);
  let events: EventDefinitions = EventDefinitions::read(&mut loader, &facts);
  let rules: RuleDefinitions = RuleDefinitions::read(&mut loader, &facts, &events, &StateMachineDefinitions::default());
  let issues: Vec<String> = loader
    .finish()
    .iter()
    .map(|issue| {
      issue
        .describe()
        .replace("[rule.test]", "")
        .trim_start_matches([':', ' '])
        .to_string()
    })
    .collect();

  (rules, issues)
}

/// Returns the only issue of a rule of `fields`, which is refused for it.
fn refuse(fields: &str) -> String {
  let (rules, mut issues) = read(fields);

  assert!(rules.is_empty(), "{fields}");
  assert_eq!(issues.len(), 1, "{issues:?}");

  issues.remove(0)
}

#[test]
fn wakes_by_the_facts_a_condition_reads_unless_it_says_when() {
  let action: &str = "do.1 = { action = stagger, entity = guide }";
  let (rules, issues) = read(&format!("if = robbed and is_alive(guide)\n{action}"));

  assert_eq!(issues, Vec::<String>::new());
  assert!(matches!(
    rules.iter().next().map(|(_, rule)| &rule.trigger),
    Some(RuleTrigger::Reads(reads)) if reads.len() == 3 && reads.contains(&WorldRead::Life)
  ));

  let (rules, issues) = read(&format!("when = {{ every = 0.5 }}\nif = robbed\n{action}"));

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(rules.list_intervals().len(), 1);
}

#[test]
fn wakes_by_a_fact_an_entity_is_compared_with() {
  let (rules, issues) = read("if = guide == actor\ndo.1 = { action = stagger, entity = guide }");

  assert_eq!(issues, Vec::<String>::new());
  assert!(matches!(
    rules.iter().next().map(|(_, rule)| &rule.trigger),
    Some(RuleTrigger::Reads(reads)) if reads.len() == 1
  ));
}

#[test]
fn refuses_a_rule_that_never_runs_or_never_does_anything() {
  let action: &str = "do.1 = { action = set_fact, fact = robbed }";

  for (fields, issue) in [
    (
      format!("if = chance(0.5)\n{action}"),
      "never runs, as its 'if' reads nothing that changes: write 'when.changed', 'when.event' or 'when.every'",
    ),
    (
      format!("if = robbed and health(actor) < 0.5\n{action}"),
      "waits for a change of what its 'if' reads, and nothing tells when 'health' changes: write 'when.changed' with \
       the facts to wait for, 'when.event' or 'when.every'",
    ),
    (
      format!("when = {{ every = 1, event = death }}\n{action}"),
      "waits for more than one thing: write 'changed', 'event' or 'every'",
    ),
    (
      format!("when.changed = []\nif = robbed\n{action}"),
      "names nothing to wait for: write 'changed', 'event' or 'every'",
    ),
    (
      format!("when = {{ changed = robbed, event = death }}\n{action}"),
      "waits for more than one thing: write 'changed', 'event' or 'every'",
    ),
    (
      format!("when.changed = robbed\nif = is_alive(subject)\n{action}"),
      "names 'subject', which only what waits for an event has",
    ),
    (
      String::from("if = robbed"),
      "does nothing: write its first action as 'do.1'",
    ),
    (
      format!("when.every = 1\nif = is_alive(subject)\n{action}"),
      "names 'subject', which only what waits for an event has",
    ),
    (
      format!("when.event = hit\nif = killer == actor\n{action}"),
      "names 'killer', which only what waits for 'death' has",
    ),
    (
      String::from("when.event = death\ndo.1 = { action = stagger, entity = attacker }"),
      "names 'attacker', which only what waits for 'hit' or 'hit_refused' has",
    ),
  ] {
    assert_eq!(refuse(&fields), issue);
  }
}

#[test]
fn checks_an_action_by_the_fields_and_values_its_name_picks() {
  let tell = |record: &str| -> Vec<String> { read(&format!("if = robbed\ndo.1 = {{ {record} }}")).1 };

  for (record, issues) in [
    (
      "action = stager, entity = actor",
      ["do.1.action: 'stager' is no choice; did you mean 'stagger'?"].as_slice(),
    ),
    ("action = stagger", ["do.1.entity: is missing"].as_slice()),
    (
      "action = stagger, entity = gide",
      [
        "do.1.entity: 'gide' is no entity: write 'actor', a role such as 'subject', or a fact that holds one; did you \
         mean 'guide'?",
      ]
      .as_slice(),
    ),
    (
      "action = set_health, entity = actor, health = 2",
      ["do.1.health: is 2, and takes a number from 0 to 1"].as_slice(),
    ),
    (
      "action = set_fact, fact = brought, value = five",
      ["do.1: cannot set the fact 'brought': 'five' is no whole number from -2147483648 to 2147483647"].as_slice(),
    ),
    (
      "action = set_fact, fact = guide, value = 7",
      [
        "do.1: cannot set the fact 'guide': '7' is no entity: write 'actor', a role such as 'subject', or a fact that \
         holds one",
      ]
      .as_slice(),
    ),
    (
      "action = add_fact, fact = robbed",
      ["do.1: cannot add to the fact 'robbed', which is no integer"].as_slice(),
    ),
    (
      "action = add_fact, fact = brought, amount = two",
      ["do.1.amount: 'two' is no whole number from -2147483648 to 2147483647"].as_slice(),
    ),
    (
      "action = set_fact, fact = robbed, entity = actor",
      ["do.1.entity: nothing reads it"].as_slice(),
    ),
  ] {
    assert_eq!(tell(record), issues, "{record}");
  }
}

#[test]
fn checks_a_patched_action_by_the_name_the_patch_leaves_it() {
  let fields: &str = "if = robbed\ndo.1 = { action = set_health, entity = actor, health = 0.5 }";
  let (rules, issues) = read_patched(fields, "![rule.test]\ndo.1.health = 1\n");

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(
    rules.iter().next().map(|(_, rule)| rule.actions[0].get_text()),
    Some("action = set_health, entity = actor, health = 1")
  );

  let (_, issues) = read_patched(fields, "![rule.test]\ndo.1.action = stagger\n");

  assert_eq!(issues, ["do.1.health: nothing reads it"]);
}

#[test]
fn exports_a_rule_by_its_texts_and_names_no_fact_by_its_number() {
  let action: &str = "do.1 = { action = set_fact, fact = robbed }";
  let export = |fields: &str| -> Vec<String> {
    ValueRows::list(&read(&format!("{fields}\n{action}")).0).expect("rows")[..]
      .iter()
      .filter(|row| row.contains("trigger") || row.contains("condition"))
      .cloned()
      .collect()
  };

  assert_eq!(
    export("if = robbed"),
    [r#"["test"].condition = "robbed""#, r#"["test"].trigger = reads"#]
  );
  assert_eq!(
    export("when.every = 0.7"),
    [r#"["test"].condition = null"#, r#"["test"].trigger.interval = 0.7"#]
  );
  assert_eq!(
    export("when.event = death"),
    [r#"["test"].condition = null"#, r#"["test"].trigger.event = "death""#]
  );
}

#[test]
fn tells_once_of_an_action_that_is_not_done() {
  let (rules, _) = read("if = robbed\ndo.1 = { action = set_fact, fact = brought, value = 1 }");
  let machines: StateMachineDefinitions = StateMachineDefinitions::default();
  let mut trace: LogicTrace = LogicTrace::default();
  let mut fail = |tick: u64, error: Option<GameActionError>| -> Vec<String> {
    trace.push(LogicFiring {
      tick,
      source: LogicSource::Rule(rules.find("test").expect("the rule")),
      cause: LogicCause::Start,
      roles: ExpressionRoles::default(),
      terms: Vec::new(),
      actions: vec![LogicActionOutcome {
        text: Arc::from("action = set_fact"),
        error,
      }],
    });

    trace
      .take_failures()
      .iter()
      .map(|failure| failure.describe(&rules, &machines))
      .collect()
  };

  assert_eq!(fail(1, None), Vec::<String>::new());
  assert_eq!(
    fail(2, Some(GameActionError::EntityNotFound)),
    ["An action of rule 'test' is not done, 'action = set_fact': the entity it names is not there"]
  );
  assert_eq!(
    fail(3, Some(GameActionError::EntityNotFound)),
    Vec::<String>::new(),
    "it runs on every tick"
  );
  assert_eq!(fail(4, Some(GameActionError::Event(EventError::TooMany))).len(), 1);
  assert!(fail(5, Some(GameActionError::Event(EventError::TooMany))).is_empty());
}

#[test]
fn keeps_a_failure_for_the_log_when_later_firings_push_it_out() {
  let (rules, _) = read("if = robbed\ndo.1 = { action = set_fact, fact = brought, value = 1 }");
  let mut trace: LogicTrace = LogicTrace::default();

  for number in 0..=LogicTrace::CAPACITY {
    trace.push(LogicFiring {
      tick: 1,
      source: LogicSource::Rule(rules.find("test").expect("the rule")),
      cause: LogicCause::Start,
      roles: ExpressionRoles::default(),
      terms: Vec::new(),
      actions: vec![LogicActionOutcome {
        text: Arc::from("action = set_fact"),
        error: (number == 0).then_some(GameActionError::EntityNotFound),
      }],
    });
  }

  assert!(trace.iter().all(|firing| firing.actions[0].error.is_none()));
  assert_eq!(trace.take_failures().len(), 1);
}
