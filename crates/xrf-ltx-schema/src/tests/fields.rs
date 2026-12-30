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
