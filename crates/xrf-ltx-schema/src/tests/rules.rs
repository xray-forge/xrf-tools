//! Rules between schemas.

use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_rules::LtxSchemaRules;
use crate::tests::fixtures::{list_issues, read, read_clean};
use crate::value::ltx_schema_type::LtxSchemaType;

/// Checks that each of `cases`, the lines of a file, has the one issue beside it.
fn check_cases(cases: &[(&str, &str)]) {
  let wrong: Vec<String> = cases
    .iter()
    .filter_map(|(lines, expected)| {
      let found: Vec<String> = list_issues(&read(lines));

      (found.len() != 1 || found[0] != format!("a.schema.ltx:{expected}")).then(|| format!("{lines:?}: {found:?}"))
    })
    .collect();

  assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_name_must_be_of_a_schema() {
  check_cases(&[
    (
      "[$one]\nx = $on",
      "3: [$one] x: 'on' is no schema of these files; did you mean 'one'?",
    ),
    (
      "[$one]\nx = { reference = $far }",
      "3: [$one] x: 'far' is no schema of these files",
    ),
    (
      "[$one]\nx = { values = { items = $far } }",
      "3: [$one] x: 'far' is no schema of these files",
    ),
    (
      "[$one]\n\"x.*\" = $far",
      "3: [$one] \"x.*\": 'far' is no schema of these files",
    ),
    ("[$one]\n* = $far", "3: [$one] *: 'far' is no schema of these files"),
    (
      "[$one]\nx = { enum = [a] }\nx.mapping.a = $far",
      "4: [$one] x.mapping.a: 'far' is no schema of these files",
    ),
  ]);
}

#[test]
fn a_type_must_stand_where_its_value_can_be_written() {
  check_cases(&[
    (
      "[$a]\nx = { any_of = [f32, { items = f32 }] }",
      "3: [$a] x: takes any of several types, each of which is one text",
    ),
    (
      "[$a]\n@kind = a\nx = { any_of = [section, { reference = $a }] }",
      "4: [$a] x: takes any of several types, of which one alone is a name",
    ),
    (
      "[$a]\nx = vector[]",
      "3: [$a] x: is a list, whose items are each one text without commas, or a part",
    ),
    (
      "[$a]\nx = { tuple = [f32, rgb] }",
      "3: [$a] x: is a tuple, whose values are each one text without commas",
    ),
    (
      "[$a]\nx = { keys = vector, values = f32 }",
      "3: [$a] x: is a map, whose names are each one text without commas",
    ),
    (
      "[$a]\nx = { values = { values = f32 } }",
      "3: [$a] x: is a map, whose values are each a part or stand on one line",
    ),
  ]);
}

#[test]
fn a_default_must_be_a_value_of_its_field() {
  check_cases(&[
    (
      "[$a]\nx = { type = u8, default = 300 }",
      "3: [$a] x: its default '300' is no whole number from 0 to 255",
    ),
    (
      "[$a]\nx = { type = $b, default = 10 }\n[$b]\n@value = { type = u8, maximum = 9 }",
      "3: [$a] x: its default is 10, and takes a number to 9",
    ),
    (
      "[$a]\nx = { tuple = [f32, bool], default = [1, 2] }",
      "3: [$a] x: its default '2' is neither 'true' nor 'false'",
    ),
    (
      "[$a]\nx = { type = $b, default = 1 }\n[$b]\ny = f32",
      "3: [$a] x: has a default, which goes with a value and not with fields",
    ),
  ]);
  read_clean("[$a]\nx = { type = vector, default = [0, 1, 0] }\ny = { items = u8, default = [1, 2] }");
}

#[test]
fn a_schema_of_one_value_has_no_fields_and_a_kind_has_one_schema() {
  check_cases(&[
    (
      "[$a]\n@value = f32\nx = f32",
      "3: [$a] @value: describes one value, which has neither fields nor a kind",
    ),
    (
      "[$a]\n@kind = k\n[$b]\n@kind = k",
      "5: [$b] @kind: 'k' is governed by $a already",
    ),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.p = $b\n[$b]\n@value = f32",
      "4: [$a] x.mapping.p: maps to $b, which describes one value and has no fields",
    ),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.q = $a",
      "4: [$a] x.mapping.q: 'q' is no word of the field",
    ),
    (
      "[$a]\n\"x\\d\" = { enum = [p] }\n\"x\\d\".mapping.p = $a",
      "3: [$a] \"x\\d\": maps its words to schemas, which only a field with a name of its own does",
    ),
  ]);
}

#[test]
fn a_schema_that_never_ends_is_refused() {
  check_cases(&[
    (
      "[$a]\n@value = { any_of = [f32, $a] }",
      "3: [$a] @value: is described by itself",
    ),
    ("[$a]\n@value = $a\nx = f32", "3: [$a] @value: is described by itself"),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.p = $a",
      "4: [$a] x.mapping.p: joins the fields of its own schema again",
    ),
    (
      "[$a]\nx = $a",
      "3: [$a] x: needs a part that needs itself, and so never ends: make it optional",
    ),
    (
      "[$a]\nx = $a[]",
      "3: [$a] x: needs a part that needs itself, and so never ends: make it optional",
    ),
  ]);
  // Each of these ends where nothing more is written.
  read_clean(
    "[$a]\nx = ?$a\ny = ?$a[]\nz = { values = $a, optional = true }\n\
     [$rule]\nact = { enum = [once, all] }\nact.mapping.all = $all\n[$all]\nfirst = $rule",
  );
}

#[test]
fn a_set_that_no_file_filled_keeps_the_same_rules() {
  let mut schemas: LtxSchemaSet = LtxSchemaSet::default();
  let mut schema: LtxSchema = LtxSchema::default();

  schema.fields.insert(
    String::from("fire"),
    LtxSchemaField::new(
      LtxSchemaType::Schema(String::from("weapon")),
      LtxSchemaPresence::Required,
    ),
  );
  schemas.insert("weapon", schema);

  assert_eq!(
    LtxSchemaRules::check(&schemas),
    [LtxSchemaDefect {
      schema: String::from("weapon"),
      declaration: String::from("fire"),
      word: None,
      is_unresolved: false,
      message: String::from("needs a part that needs itself, and so never ends: make it optional"),
    }]
  );
}

#[test]
fn unions_that_name_each_other_along_many_ways_are_followed_once() {
  let mut lines: String = String::from("[$a]\nx = $v0[]\n");

  for level in 0..60 {
    let next: usize = level + 1;

    lines += &format!("[$v{level}]\n@value = {{ any_of = [$v{next}, {{ any_of = [$v{next}, f32] }}] }}\n");
  }

  let schemas: LtxSchemaSet = read_clean(&format!("{lines}[$v60]\n@value = bool"));
  let value: &LtxSchemaType = &schemas.get("v0").expect("a schema").value.clone().expect("a value");

  assert!(schemas.check_text(value, "true").is_ok());
  assert_eq!(
    schemas.check_text(value, "no"),
    Err(String::from("'no' is none of these: bool; f32"))
  );
}
