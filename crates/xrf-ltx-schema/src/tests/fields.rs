//! Fields that a part may have, with those that its words join.

use crate::model::ltx_schema_fields::LtxSchemaFields;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::tests::fixtures::read_clean;

const SCHEMAS: &str = "[$part]\n\
   mode = { enum = [plain, near, far] }\n\
   mode.mapping.near = $near\n\
   mode.mapping.far = $far\n\
   size = f32\n\
   \"wp_\\d+\" = u8\n\
   [$near]\n\
   size = bool\n\
   wp_1 = string\n\
   side = { enum = [left], default = left }\n\
   side.mapping.left = $left\n\
   * = f32\n\
   [$far]\n\
   distance = f32\n\
   [$left]\n\
   angle = ?f32";

/// Joins the fields of `$part`, where `mode` holds `word`.
fn join<'a>(schemas: &'a LtxSchemaSet, word: Option<&str>) -> LtxSchemaFields<'a> {
  schemas.join_fields(schemas.get("part").expect("a schema"), |name| {
    word.filter(|_| name == "mode")
  })
}

#[test]
fn a_word_joins_the_fields_of_its_schema_and_of_those_that_one_joins() {
  let schemas: LtxSchemaSet = read_clean(SCHEMAS);
  let cases: &[(Option<&str>, &[&str], bool)] = &[
    (Some("plain"), &["mode", "size"], false),
    (Some("far"), &["mode", "size", "distance"], false),
    (Some("near"), &["mode", "size", "wp_1", "side", "angle"], false),
    // The field needs a word, one of its own.
    (None, &["mode", "size"], true),
    (Some("nearr"), &["mode", "size"], true),
    (Some(""), &["mode", "size"], true),
  ];

  for (word, names, is_unpicked) in cases {
    let fields: LtxSchemaFields<'_> = join(&schemas, *word);

    assert_eq!(
      fields.iter().map(|(name, _)| name).collect::<Vec<_>>(),
      *names,
      "{word:?}"
    );
    assert_eq!(fields.is_unpicked(), *is_unpicked, "{word:?}");
  }
}

#[test]
fn a_name_wins_over_a_pattern_and_a_pattern_over_the_rest_in_whichever_schema_they_stand() {
  let schemas: LtxSchemaSet = read_clean(SCHEMAS);
  let near: LtxSchemaFields<'_> = join(&schemas, Some("near"));
  let describe = |name: &str| near.find(name).map(|field| field.value.to_string());

  // The part's own `size` stands in place of the joined one.
  assert_eq!(describe("size").as_deref(), Some("f32"));
  assert_eq!(describe("wp_1").as_deref(), Some("string"));
  assert_eq!(describe("wp_2").as_deref(), Some("u8"));
  assert_eq!(describe("other").as_deref(), Some("f32"));
  assert!(near.is_named("wp_1") && !near.is_named("wp_2"));
  assert!(join(&schemas, Some("far")).find("other").is_none());
}

#[test]
fn the_later_of_two_patterns_wins_and_a_child_s_over_its_parent_s() {
  let schemas: LtxSchemaSet = read_clean("[$a]:$b\n\"wp_1|look\" = bool\n[$b]\n\"wp_.*\" = f32\n\"wp_\\d+\" = u8");
  let fields: LtxSchemaFields<'_> = schemas.join_fields(schemas.get("a").expect("a schema"), |_| None);
  let describe = |name: &str| fields.find(name).map(|field| field.value.to_string());

  for (name, expected) in [
    ("wp_1", Some("bool")),
    ("look", Some("bool")),
    ("wp_2", Some("u8")),
    ("wp_x", Some("f32")),
    // Each side of the `|` is a whole name.
    ("wp_1x", Some("f32")),
    ("looks", None),
  ] {
    assert_eq!(describe(name).as_deref(), expected, "{name}");
  }
}

#[test]
fn a_pattern_written_anew_wins_over_those_of_every_parent() {
  let schemas: LtxSchemaSet = read_clean(
    "[$first]\n\"a.*\" = f32\n\".*_x\" = string\n[$second]\n\"a.*\" = bool\n\
     [$child]:$first\n\"a.*\" = u32\n[$both]:$first,$second",
  );

  for (schema, expected) in [("first", "string"), ("child", "u32"), ("both", "bool")] {
    let fields: LtxSchemaFields<'_> = schemas.join_fields(schemas.get(schema).expect("a schema"), |_| None);

    assert_eq!(
      fields.find("a_x").map(|field| field.value.to_string()).as_deref(),
      Some(expected),
      "{schema}"
    );
  }
}

#[test]
fn a_field_that_may_hold_parts_or_names_is_told_from_one_value() {
  let schemas: LtxSchemaSet = read_clean(
    "[$a]\npart = $b\nparts = $b[]\nmap = { values = f32 }\nany = any\nnumber = f32\nnumbers = f32[]\n\
     shared = $c\n[$b]\nx = f32\n[$c]\n@value = f32",
  );
  let holding: Vec<&str> = schemas
    .get("a")
    .expect("a schema")
    .fields
    .iter()
    .filter(|(_, field)| schemas.holds_parts(&field.value))
    .map(|(name, _)| name.as_str())
    .collect();

  assert_eq!(holding, ["part", "parts", "map", "any"]);
}
