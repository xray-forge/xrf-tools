//! Rules read from definitions: what each trigger wakes, what is refused and what the log is told of.

use std::sync::Arc;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_expression::ExpressionFields;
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
type = object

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
  let events: EventDefinitions = EventDefinitions::read(&mut loader);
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
  let action: &str = "do = stagger(fact.guide)";
  let (rules, issues) = read(&format!("if = fact.robbed and is_alive(fact.guide)\n{action}"));

  assert_eq!(issues, Vec::<String>::new());
  assert!(matches!(
    rules.iter().next().map(|(_, rule)| &rule.trigger),
    Some(RuleTrigger::Reads(reads)) if reads.len() == 3 && reads.contains(&WorldRead::Life)
  ));

  let (rules, issues) = read(&format!("every = 0.5\nif = fact.robbed\n{action}"));

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(rules.list_intervals().len(), 1);
}

#[test]
fn wakes_by_a_fact_an_object_is_compared_with() {
  let (rules, issues) = read("if = fact.guide == actor\ndo = stagger(fact.guide)");

  assert_eq!(issues, Vec::<String>::new());
  assert!(matches!(
    rules.iter().next().map(|(_, rule)| &rule.trigger),
    Some(RuleTrigger::Reads(reads)) if reads.len() == 1
  ));
}

#[test]
fn refuses_a_rule_that_never_runs_or_never_does_anything() {
  let action: &str = "do = set_fact(robbed)";

  for (fields, issue) in [
    (
      format!("if = chance(0.5)\n{action}"),
      "never runs, as its 'if' reads nothing that changes: write 'on', 'changed', 'every' or 'every_game'",
    ),
    (
      format!("if = fact.robbed and health(actor) < 0.5\n{action}"),
      "waits for a change of what its 'if' reads, and nothing tells when 'health' changes: write 'changed' with \
       the facts to wait for, 'on', 'every' or 'every_game'",
    ),
    (
      format!("if = fact.guide == object.zat_guide\n{action}"),
      "waits for a change of what its 'if' reads, and nothing tells when 'object.zat_guide' changes: write 'changed' \
       with the facts to wait for, 'on', 'every' or 'every_game'",
    ),
    (
      format!("every = 1\non = death\n{action}"),
      "waits for more than one thing: write one of 'on', 'changed', 'every' and 'every_game'",
    ),
    (
      format!("every = 1\nevery_game = 60\n{action}"),
      "waits for more than one thing: write one of 'on', 'changed', 'every' and 'every_game'",
    ),
    (
      format!("changed = robbed\non = death\n{action}"),
      "waits for more than one thing: write one of 'on', 'changed', 'every' and 'every_game'",
    ),
    (
      format!("changed = robbed\nif = is_alive(event.subject)\n{action}"),
      "if: 'event.subject' is known only to what waits for an event that has one (character 10)",
    ),
    (
      String::from("if = fact.robbed"),
      "does nothing: write its actions as 'do = set_fact(name)'",
    ),
    (
      format!("every = 1\nif = is_alive(event.subject)\n{action}"),
      "if: 'event.subject' is known only to what waits for an event that has one (character 10)",
    ),
    (
      format!("on = hit\nif = event.killer == actor\n{action}"),
      "if: the event waited for does not tell 'killer': it has 'event.subject', 'event.attacker', 'event.amount', \
       'event.bone' (character 1)",
    ),
    (
      String::from("on = death\ndo = stagger(event.attacker)"),
      "do.1.object: the event waited for does not tell 'attacker': it has 'event.subject', 'event.killer'",
    ),
  ] {
    assert_eq!(refuse(&fields), issue);
  }
}

#[test]
fn checks_an_action_by_the_fields_and_values_its_name_picks() {
  let tell = |call: &str| -> Vec<String> { read(&format!("if = fact.robbed\ndo = {call}")).1 };

  for (call, issues) in [
    ("stagger()", ["do.1.object: is missing"].as_slice()),
    (
      "stagger(fact.gide)",
      ["do.1.object: no definition declares a fact 'gide'; did you mean 'fact.guide'?"].as_slice(),
    ),
    (
      "stagger(guide)",
      ["do.1.object: 'guide' is a name here: write 'fact.guide' to read the fact"].as_slice(),
    ),
    (
      "stagger(event.subject)",
      ["do.1.object: 'event.subject' is known only to what waits for an event that has one"].as_slice(),
    ),
    (
      "set_health(actor, 2)",
      ["do.1.health: is 2, and takes a number from 0 to 1"].as_slice(),
    ),
    (
      "set_fact(brought, five)",
      ["do.1: cannot set the fact 'brought': 'five' is no whole number from -2147483648 to 2147483647"].as_slice(),
    ),
    (
      "set_fact(guide, 7)",
      ["do.1: cannot set the fact 'guide': '7' is no object: write 'actor', a fact as 'fact.<name>' or a placed object as 'object.<name>'"].as_slice(),
    ),
    (
      "set_fact(brought, robbed)",
      ["do.1: cannot set the fact 'brought': 'robbed' is no whole number from -2147483648 to 2147483647"].as_slice(),
    ),
    (
      "set_fact(brought, fact.robbed)",
      ["do.1: cannot set the fact 'brought': 'fact.robbed' is of the type 'boolean', not 'integer'"].as_slice(),
    ),
    ("set_fact(brought, fact.brought)", [].as_slice()),
    (
      "set_fact(guide, \"fact.guide\")",
      ["do.1: cannot set the fact 'guide': '\"fact.guide\"' is a text, and an object stands here"].as_slice(),
    ),
    (
      "set_fact(fact.brought, 1)",
      ["do.1.fact: 'fact.brought' reads a value, and only the name of a definition stands here"].as_slice(),
    ),
    (
      "increment_fact(robbed)",
      ["do.1: cannot add to the fact 'robbed', which is no integer"].as_slice(),
    ),
    (
      "add_fact(robbed, 2)",
      ["do.1: cannot add to the fact 'robbed', which is no integer"].as_slice(),
    ),
    ("add_fact(brought, fact.brought)", [].as_slice()),
    (
      "set_health(fact.guide, fact.robbed)",
      ["do.1.health: 'fact.robbed' is of the type 'boolean', and a number stands here"].as_slice(),
    ),
    (
      "add_fact(brought, fact.brougt)",
      ["do.1.amount: no definition declares a fact 'brougt'; did you mean 'fact.brought'?"].as_slice(),
    ),
    ("add_fact(brought)", ["do.1.amount: is missing"].as_slice()),
    (
      "add_fact(brought, two)",
      ["do.1.amount: 'two' is no whole number from -2147483648 to 2147483647"].as_slice(),
    ),
    (
      "set_fact(robbed, object = actor)",
      ["do.1.object: nothing reads it"].as_slice(),
    ),
  ] {
    assert_eq!(tell(call), issues, "{call}");
  }
}

#[test]
fn checks_a_patched_action_by_the_name_the_patch_leaves_it() {
  let fields: &str = "if = fact.robbed\ndo = set_health(actor, 0.5)";
  let (rules, issues) = read_patched(fields, "![rule.test]\ndo.1.health = 1\n");

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(
    rules.iter().next().map(|(_, rule)| rule.actions[0].get_text()),
    Some("set_health(actor, 1)")
  );

  let (_, issues) = read_patched(fields, "![rule.test]\ndo.1.action = stagger\n");

  assert_eq!(issues, ["do.1.health: nothing reads it"]);
}

#[test]
fn exports_a_rule_by_its_texts_and_names_no_fact_by_its_number() {
  let action: &str = "do = set_fact(robbed)";
  let export = |fields: &str| -> Vec<String> {
    ValueRows::list(&read(&format!("{fields}\n{action}")).0).expect("rows")[..]
      .iter()
      .filter(|row| row.contains("trigger") || row.contains("condition"))
      .cloned()
      .collect()
  };

  assert_eq!(
    export("if = fact.robbed"),
    [r#"["test"].condition = "fact.robbed""#, r#"["test"].trigger = reads"#]
  );
  assert_eq!(
    export("every = 0.7"),
    [r#"["test"].condition = null"#, r#"["test"].trigger.interval = 0.7"#]
  );
  assert_eq!(
    export("on = death"),
    [r#"["test"].condition = null"#, r#"["test"].trigger.event = "death""#]
  );
}

#[test]
fn tells_once_of_an_action_that_is_not_done() {
  let (rules, _) = read("if = fact.robbed\ndo = set_fact(brought, 1)");
  let machines: StateMachineDefinitions = StateMachineDefinitions::default();
  let mut trace: LogicTrace = LogicTrace::default();
  let mut fail = |tick: u64, error: Option<GameActionError>| -> Vec<String> {
    trace.push(LogicFiring {
      tick,
      source: LogicSource::Rule(rules.find("test").expect("the rule")),
      cause: LogicCause::Start,
      fields: ExpressionFields::default(),
      terms: Vec::new(),
      actions: vec![LogicActionOutcome {
        text: Arc::from("set_fact(brought, 1)"),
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
    fail(2, Some(GameActionError::ObjectNotFound)),
    ["An action of rule 'test' is not done, 'set_fact(brought, 1)': the object it names is not there"]
  );
  assert_eq!(
    fail(3, Some(GameActionError::ObjectNotFound)),
    Vec::<String>::new(),
    "it runs on every tick"
  );
  assert_eq!(fail(4, Some(GameActionError::Event(EventError::TooMany))).len(), 1);
  assert!(fail(5, Some(GameActionError::Event(EventError::TooMany))).is_empty());
}

#[test]
fn keeps_a_failure_for_the_log_when_later_firings_push_it_out() {
  let (rules, _) = read("if = fact.robbed\ndo = set_fact(brought, 1)");
  let mut trace: LogicTrace = LogicTrace::default();

  for number in 0..=LogicTrace::CAPACITY {
    trace.push(LogicFiring {
      tick: 1,
      source: LogicSource::Rule(rules.find("test").expect("the rule")),
      cause: LogicCause::Start,
      fields: ExpressionFields::default(),
      terms: Vec::new(),
      actions: vec![LogicActionOutcome {
        text: Arc::from("set_fact(brought, 1)"),
        error: (number == 0).then_some(GameActionError::ObjectNotFound),
      }],
    });
  }

  assert!(trace.iter().all(|firing| firing.actions[0].error.is_none()));
  assert_eq!(trace.take_failures().len(), 1);
}
