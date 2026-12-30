//! Whole trees against schemas.

use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading};

use crate::check::definition_tree_checker::DefinitionTreeChecker;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::tests::fixtures::{BASE, layer};
use crate::tree::definition_tree::DefinitionTree;

const SCHEMAS: &str = "\
[$event]
@kind = event
@built_in = [death, hit]

[$rule]
@kind = rule
event = { reference = $event }
when = ?$rule.when

[$rule.when]
after = f32
";

/// Checks `text` against `schemas` and returns each issue as a line.
fn check(schemas: &str, text: &str) -> Vec<String> {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("a.schema.ltx", schemas);

  let LtxSchemaReading { schemas, .. } = reader.read();
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let mut tree: DefinitionTree = DefinitionTree::read(
    &[layer(&[(BASE, text)])],
    &DefinitionKindParts::from(&schemas),
    &mut issues,
  );

  DefinitionTreeChecker::check(&mut tree, &schemas, &mut issues);
  issues.sort();

  issues.iter().map(ToString::to_string).collect()
}

#[test]
fn a_definition_may_name_one_that_another_declares_or_that_is_built_in() {
  assert_eq!(
    check(
      SCHEMAS,
      "[event.opened]\n[rule.a]\nevent = opened\n[rule.b]\nevent = death\n[rule.c]\nevent = deaht\n[event.hit]\n"
    ),
    [
      "base.ltx:7: failure: [rule.c] event: nothing declares [event.deaht]; did you mean 'death'?",
      "base.ltx:8: failure: [event.hit]: is one the game declares itself: name it otherwise",
    ]
  );
}

#[test]
fn a_kind_without_a_schema_fails_and_tells_the_closest() {
  assert_eq!(
    check(SCHEMAS, "[rul.a]\nevent = hit\n"),
    ["base.ltx:1: failure: [rul.a]: no schema governs the kind 'rul'; did you mean 'rule'?"]
  );
  assert_eq!(
    check("", "[rule.a]\n"),
    ["base.ltx:1: failure: [rule.a]: no schema governs the kind 'rule'"]
  );
}

#[test]
fn a_misspelt_part_is_warned_of_as_a_definition_of_its_own() {
  assert_eq!(
    check(SCHEMAS, "[rule.a]\nevent = hit\n[rule.a.wehn]\nevent = hit\n"),
    ["base.ltx:3: warning: [rule.a.wehn]: is a definition of its own beside [rule.a]; did you mean its field 'when'?"]
  );
  assert!(check(SCHEMAS, "[rule.a]\nevent = hit\n[rule.a.evnet]\nevent = hit\n").is_empty());
}

#[test]
fn a_name_lost_with_a_schema_s_line_is_not_reported_as_missing() {
  let broken: String = SCHEMAS.replace("[death, hit]", "death");

  assert!(check(&broken, "[rule.a]\nevent = hit\n").is_empty());
}

#[test]
fn a_part_lost_with_a_schema_s_line_is_not_checked_as_a_definition() {
  let broken: String = SCHEMAS
    .replace("[$rule]\n", "[$rule]:$absent\n")
    .replace("when = ?$rule.when\n", "");

  assert!(check(&broken, "[rule.a]\nevent = hit\n[rule.a.when]\nafter = 1\n").is_empty());
}

#[test]
fn a_part_inside_itself_is_checked_down_to_the_deepest_path_a_file_may_write() {
  let schemas: &str = "[$node]\n@kind = node\nnext = ?$node.next\n[$node.next]\nnext = ?$node.next\nvalue = ?u8\n";
  // The header, the field and the record add up to one path, of `names` with its `value`.
  let nest = |names: usize| -> [String; 2] {
    let parts: String = "next.".repeat(names - 9);

    [
      format!("[node.a]\n{}value = 1\n", "next.".repeat(names - 1)),
      format!("[node.a.next.next.next.next]\n{parts}next = {{ next.next = {{ next.value = 1 }} }}\n"),
    ]
  };

  for text in nest(DefinitionKey::MAX_NAMES) {
    assert_eq!(check(schemas, &text), Vec::<String>::new(), "{text}");
  }

  for text in nest(DefinitionKey::MAX_NAMES + 1).into_iter().chain(nest(20_000)) {
    let refused: Vec<String> = check(schemas, &text);

    assert_eq!(refused.len(), 1);
    assert!(refused[0].ends_with("has more than 32 names between dots"));
  }
}
