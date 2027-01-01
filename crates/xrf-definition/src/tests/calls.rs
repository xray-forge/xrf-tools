//! Calls read as the records they stand for.

use xrf_ltx::LtxValue;
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading, LtxSchemaSet};

use crate::call::definition_calls::DefinitionCalls;
use crate::check::definition_tree_checker::DefinitionTreeChecker;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::source::definition_layer::DefinitionLayer;
use crate::tests::fixtures::{BASE, MOD, layer};
use crate::tree::definition_tree::DefinitionTree;

const SCHEMAS: &str = "\
[$rule]
@kind = rule
if = ?condition
do = $action[]
first = { type = $action, optional = true }
states = { values = $state, optional = true }

[$state]
enter = { items = $action, optional = true }

[$action]
@call = action
action = { enum = [give, start, emit, stop, place] }
action.mapping.give = $action.give
action.mapping.start = $action.start
action.mapping.emit = $action.emit
action.mapping.place = $action.place

[$action.give]
entity = string
item = string
count = { type = u8, default = 1 }

[$action.start]
entity = ?string
machine = string
state = ?string

[$action.emit]
event = string
roles = { values = string, optional = true }

[$action.place]
position = vector
";

fn read_schemas() -> LtxSchemaSet {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("a.schema.ltx", SCHEMAS);

  let LtxSchemaReading { schemas, issues } = reader.read();

  assert!(issues.is_empty(), "{issues:?}");

  schemas
}

/// Reads `[rule.a]` that holds `body`, patched by `patch`, and returns its fields, then its issues.
fn read(body: &str, patch: &str) -> (Vec<String>, Vec<String>) {
  let schemas: LtxSchemaSet = read_schemas();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let layers: [DefinitionLayer; 2] = [
    layer(&[(BASE, &format!("[rule.a]\n{body}\n"))]),
    layer(&[(MOD, &format!("![rule.a]\n{patch}\n"))]),
  ];
  let mut tree: DefinitionTree = DefinitionTree::read(&layers, &DefinitionKindParts::from(&schemas), &mut issues);

  DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);
  issues.sort();

  (
    tree
      .get(&DefinitionKey::new("rule", "a"))
      .into_iter()
      .flat_map(|entry| entry.list_fields())
      .map(|(path, field)| format!("{path} = {}", field.value))
      .collect(),
    issues.iter().map(ToString::to_string).collect(),
  )
}

/// Returns the fields of `[rule.a]` that holds `body`, which has no issue.
fn read_fields(body: &str, patch: &str) -> Vec<String> {
  let (fields, issues) = read(body, patch);

  assert!(issues.is_empty(), "{body}: {issues:?}");

  fields
}

#[test]
fn reads_each_call_as_the_record_it_stands_for() {
  for (calls, records) in [
    (
      "do = give(actor, medkit), stop()",
      "do = { 1 = { action = give, entity = actor, item = medkit }, 2 = { action = stop } }",
    ),
    (
      "do = [give(actor, count = 2, item = \"a, b\")]",
      "do.1 = { action = give, entity = actor, item = \"a, b\", count = 2 }",
    ),
    (
      "do.1 = start(camp.guard, calm, entity = subject)",
      "do.1 = { action = start, machine = camp.guard, state = calm, entity = subject }",
    ),
    (
      "do = emit(ambush, leader = nearest(actor, stalker))",
      "do.1 = { action = emit, event = ambush, roles.leader = nearest(actor, stalker) }",
    ),
    (
      "do = place((1, -2, 3))",
      "do.1 = { action = place, position = [1, -2, 3] }",
    ),
    (
      "do = stop()\nfirst = stop()\nstates.calm = { enter = [stop(), give(actor, medkit)] }",
      "do.1.action = stop\nfirst.action = stop\nstates.calm.enter.1.action = stop\n\
       states.calm.enter.2 = { action = give, entity = actor, item = medkit }",
    ),
    (
      "do = stop()\n[rule.a.states.calm]\nenter = stop()",
      "do.1.action = stop\nstates.calm.enter.1.action = stop",
    ),
  ] {
    assert_eq!(read_fields(calls, ""), read_fields(records, ""), "{calls}");
  }
}

#[test]
fn a_condition_keeps_its_own_calls() {
  assert_eq!(
    read_fields("if = give(actor, medkit)\ndo = stop()", ""),
    ["do.1.action = stop", "if = give(actor, medkit)"]
  );
}

#[test]
fn a_patch_changes_a_value_of_a_call_replaces_calls_and_adds_them() {
  let body: &str = "do = give(actor, medkit), stop()";

  for (patch, records) in [
    (
      "do.1.item = bandage",
      "do.1 = { action = give, entity = actor, item = bandage }\ndo.2.action = stop",
    ),
    ("do = stop()", "do.1.action = stop"),
    (
      ">do = { action = give, entity = guide, item = bread }",
      "do.1 = { action = give, entity = actor, item = medkit }\ndo.2.action = stop\n\
       do.3 = { action = give, entity = guide, item = bread }",
    ),
    ("do.1 = stop()", "do.1.action = stop\ndo.2.action = stop"),
    (
      ">do = give(guide, bread), stop()",
      "do.1 = { action = give, entity = actor, item = medkit }\ndo.2.action = stop\n\
       do.3 = { action = give, entity = guide, item = bread }\ndo.4.action = stop",
    ),
  ] {
    assert_eq!(read_fields(body, patch), read_fields(records, ""), "{patch}");
  }

  let (_, issues) = read(body, "<do = stop()");

  assert_eq!(
    issues,
    [
      "mod.ltx:2: failure: [rule.a] do: removes a whole record, which '<' does not do: unset it by its number, as '!do.1'"
    ]
  );
}

#[test]
fn tells_of_a_call_that_does_not_read_at_its_line() {
  for (calls, issue) in [
    (
      "giv(actor, medkit)",
      "calls 'giv', which is no action; did you mean 'give'?",
    ),
    ("stop", "names 'stop' without calling it: write 'stop(…)'"),
    ("actor", "holds 'actor' in place of a call, such as 'name(value)'"),
    ("stop() stop()", "has a ')' that closes nothing"),
    ("give(actor, medkit", "lacks a ')'"),
    (
      "stop(actor)",
      "gives 'actor' to 'stop', which takes no value without a name",
    ),
    (
      "give(actor, medkit, 1, 2)",
      "gives '2' to 'give', which takes no more without a name than 'entity, item, count'",
    ),
    (
      "give(item = medkit, actor)",
      "gives 'actor' to 'give' after a value with a name: write those without one first",
    ),
    ("give(actor, entity = actor)", "gives 'entity' to 'give' twice"),
    (
      "place([1, 2, 3])",
      "has a '[' inside parentheses, where a list takes parentheses too: '(1, 2, 3)'",
    ),
  ] {
    let (_, issues) = read(&format!("do = {calls}"), "");

    assert_eq!(
      issues.first(),
      Some(&format!("base.ltx:2: failure: [rule.a] do: {issue}")),
      "{calls}"
    );
  }

  let (_, issues) = read("do.1 = stop(), stop()", "");

  assert_eq!(
    issues.first().map(String::as_str),
    Some("base.ltx:2: failure: [rule.a] do.1: holds 2 calls, and takes one")
  );
}

#[test]
fn a_value_of_a_call_is_checked_as_the_field_it_sets() {
  let (_, issues) = read("do = give(actor, medkit, many), give(actor, itm = medkit)", "");

  assert_eq!(
    issues,
    [
      "base.ltx:2: failure: [rule.a] do.1.count: 'many' is no whole number from 0 to 255",
      "base.ltx:2: failure: [rule.a] do.2.item: is missing",
      "base.ltx:2: warning: [rule.a] do.2.itm: nothing reads it; did you mean 'item'?",
    ]
  );
}

#[test]
fn a_mistake_in_the_schema_is_not_told_again_by_each_call() {
  for (line, broken) in [
    ("enum = [give, start, emit, stop, place]", "enum = give"),
    ("mapping.give = $action.give", "mapping.give = $action.gave"),
  ] {
    let mut reader: LtxSchemaReader = LtxSchemaReader::default();
    let text: String = SCHEMAS.replace(line, broken);

    assert_ne!(text, SCHEMAS);
    reader.add_text("a.schema.ltx", &text);

    let LtxSchemaReading { schemas, issues } = reader.read();
    let mut found: DefinitionIssues = DefinitionIssues::default();
    let layers: [DefinitionLayer; 1] = [layer(&[(BASE, "[rule.a]\ndo = give(actor, medkit)\n")])];
    let mut tree: DefinitionTree = DefinitionTree::read(&layers, &DefinitionKindParts::from(&schemas), &mut found);

    DefinitionTreeChecker::check(&mut tree, &schemas, &mut found);

    assert!(!issues.is_empty());
    assert!(found.is_empty(), "{broken}: {found:?}");
  }
}

#[test]
fn writes_a_record_as_the_call_it_stands_for() {
  let schemas: LtxSchemaSet = read_schemas();
  let parts: DefinitionKindParts = DefinitionKindParts::from(&schemas);
  let calls: &DefinitionCalls = &parts.get_calls("rule")[0].calls;
  let write = |fields: &[(&str, &str)]| -> Option<String> {
    let fields: Vec<(&str, LtxValue)> = fields
      .iter()
      .map(|(path, text)| (*path, LtxValue::parse(text).expect("a value")))
      .collect();

    calls.write(fields.iter().map(|(path, value)| (*path, value)))
  };

  for (fields, call) in [
    (
      [("action", "start"), ("entity", "subject"), ("machine", "guard")].as_slice(),
      "start(guard, entity = subject)",
    ),
    (
      &[("action", "emit"), ("event", "ambush"), ("roles.leader", "guide")],
      "emit(ambush, leader = guide)",
    ),
    (&[("action", "place"), ("position", "[1, 2, 3]")], "place((1, 2, 3))"),
    (&[("action", "place"), ("position", "1, 2, 3")], "place((1, 2, 3))"),
  ] {
    assert_eq!(write(fields).as_deref(), Some(call));
  }
}
