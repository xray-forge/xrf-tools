//! A mistake in each keyword.

use crate::tests::fixtures::{list_issues, read, read_clean};

/// Returns the issues of a schema `$a` that holds `lines`, beside a schema `$other` of one field.
fn list_mistakes(lines: &str) -> Vec<String> {
  list_issues(&read(&format!("[$other]\nx = f32\n[$a]\n{lines}")))
}

#[test]
fn a_mistake_in_each_keyword_is_refused_at_its_line() {
  let cases: &[(&str, &str)] = &[
    ("x =", "x: says no type"),
    ("x = f23", "x: 'f23' is no type; did you mean 'f32'?"),
    ("x = f32[", "x: 'f32[' is no type"),
    ("x = ?f32?", "x: has a mark out of place in 'f32?'"),
    ("x = [f32, f32]", "x: is a bare list of types: write { tuple = [..] }"),
    (
      "x = { type = f32 }",
      "x: says a name alone: write 'f32' without the braces",
    ),
    (
      "x = { type = ?f32, minimum = 1 }",
      "x: has a mark out of place in '?f32'",
    ),
    (
      "x = { optional = true }",
      "x: says no type: write one of type, enum, any_of, items, tuple, values, reference",
    ),
    (
      "x = { type = f32, enum = [a] }",
      "x: says 'type' and 'enum' at once: write one",
    ),
    ("x = { type = f32, type = u8 }", "x: 'type' is written twice"),
    (
      "x = { type = f32, minimun = 1 }",
      "x: 'minimun' is no keyword; did you mean 'minimum'?",
    ),
    (
      "x = { type = f32, description = help }",
      "x: 'description' stands on a line of its own below the field",
    ),
    (
      "x = { type = f32, optional = yes }",
      "x: takes 'optional' as 'true', or leaves it out",
    ),
    (
      "x = { type = f32, optional = true, default = 1 }",
      "x: may be left out, as it has a default",
    ),
    (
      "x = { type = f32, minimum = low }",
      "x: takes 'minimum' as a number, not 'low'",
    ),
    (
      "x = { type = f32, minimum = 1, exclusive_minimum = 1 }",
      "x: has both 'minimum' and 'exclusive_minimum'",
    ),
    (
      "x = { type = f32, maximum = 1, exclusive_maximum = 1 }",
      "x: has both 'maximum' and 'exclusive_maximum'",
    ),
    (
      "x = { type = f32, minimum = 2, maximum = 1 }",
      "x: has bounds that hold no f32",
    ),
    (
      "x = { type = f32, minimum = 1, exclusive_maximum = 1 }",
      "x: has bounds that hold no f32",
    ),
    ("x = { type = u8, minimum = 300 }", "x: has bounds that hold no u8"),
    (
      "x = { type = i8, exclusive_minimum = 0, exclusive_maximum = 1 }",
      "x: has bounds that hold no i8",
    ),
    ("x = { type = f32, minimum = 1e300 }", "x: has bounds that hold no f32"),
    (
      "x = { type = string, minimum = 2 }",
      "x: has bounds or a unit, which go with a type of number",
    ),
    (
      "x = { type = string, unit = metres }",
      "x: has bounds or a unit, which go with a type of number",
    ),
    ("x = { enum = single }", "x: takes a list in square brackets in 'enum'"),
    ("x = { enum = [a, a] }", "x: lists the word 'a' twice"),
    (
      "x = { enum = [\"a, b\"] }",
      "x: lists '\"a, b\"', and a word neither has quotes nor needs them",
    ),
    ("x = { enum = [] }", "x: lists no word"),
    ("x = { any_of = [] }", "x: takes any of several types, and lists none"),
    ("x = { tuple = [] }", "x: is a tuple, and lists no value"),
    ("x = { any_of = [f32, f23] }", "x: 'f23' is no type"),
    ("x = { items = f23 }", "x: 'f23' is no type"),
    (
      "x = { items = { type = f32, optional = true } }",
      "x: has 'optional' or 'default' inside its type",
    ),
    (
      "x = { items = f32, min_items = -1 }",
      "x: takes 'min_items' as a whole number, not '-1'",
    ),
    (
      "x = { items = f32, min_items = 3, max_items = 2 }",
      "x: takes a list of no length",
    ),
    (
      "x = { type = f32, max_items = 2 }",
      "x: has 'max_items', which goes with 'items'",
    ),
    ("x = { tuple = [f32, f23] }", "x: 'f23' is no type"),
    (
      "x = { tuple = [?f32, f32] }",
      "x: has an optional value in its tuple with a required one after it",
    ),
    (
      "x = { type = f32, keys = string }",
      "x: has 'keys', which goes with 'values'",
    ),
    ("x = { values = f23 }", "x: 'f23' is no type"),
    (
      "x = { reference = other }",
      "x: takes 'reference' as the name of a schema",
    ),
    (
      "x = f32\nx.descripton = help",
      "x.descripton: 'descripton' is no keyword of a field; did you mean 'description'?",
    ),
    (
      "x = f32\nx.description.word = help",
      "x.description.word: 'description' takes no word after it",
    ),
    ("y.description = help", "y.description: 'y' is no field of the schema"),
    ("ammo_5.45x39 = f32", "ammo_5.45x39: 'ammo_5' is no field of the schema"),
    (
      "x = { enum = [a] }\nx.enum_descriptions = help",
      "x.enum_descriptions: 'enum_descriptions' takes a word after it",
    ),
    (
      "x = { enum = [a] }\nx.enum_descriptions.b = help",
      "x.enum_descriptions.b: 'b' is no word of the field",
    ),
    (
      "x = { enum = [a] }\nx.mapping.a = other",
      "x.mapping.a: maps to a schema, whose name starts with '$'",
    ),
    ("\"wp_(\" = f32", "\"wp_(\": is no regular expression: unclosed group"),
    ("\"wp_\"junk = f32", "\"wp_\"junk: '\"wp_\"junk' is no field name"),
    ("?x = f32", "?x: '?x' is no field name"),
    ("x[] = f32", "x[]: 'x[]' is no field name"),
    ("bone_* = f32", "bone_*: 'bone_*' is no field name"),
    ("x = f32//speed", "x: holds '//' outside quotes"),
    (
      "\"wp_.*\" = ?f32",
      "\"wp_.*\": describes what is written, so it is neither optional nor has a default",
    ),
    ("* = f23", "*: 'f23' is no type"),
    ("* = ?f32", "*: describes what is written"),
    (
      "@knid = a",
      "@knid: '@knid' is no keyword of a schema; did you mean '@kind'?",
    ),
    ("@kind =", "@kind: names no kind"),
    (
      "@kind = a\n@built_in = hit",
      "@built_in: takes a list in square brackets",
    ),
    (
      "@kind = a\n@built_in = [hit, hit]",
      "@built_in: lists the word 'hit' twice",
    ),
    (
      "@kind = a\n@built_in = [{ a = b }]",
      "@built_in: lists '{ a = b }', which is no name",
    ),
    (
      "@kind = a\n@built_in = [door.opened, Hit]",
      "@built_in: lists 'Hit', which no definition can have as its name",
    ),
    (
      "@built_in = [hit]\n@knid = a",
      "@knid: '@knid' is no keyword of a schema; did you mean '@kind'?",
    ),
    (
      "@built_in = [hit]",
      "@built_in: names definitions of a kind, which '@kind' gives",
    ),
    (
      "@kind = \"weapon\"",
      "@kind: takes the kind as a header names it, not '\"weapon\"'",
    ),
    (
      "@description = \"As \"a; b\" reads.\"",
      "@description: has no closing quote: a ';' after the line's first quoted text starts a comment",
    ),
    ("@value = f23", "@value: 'f23' is no type"),
  ];
  let wrong: Vec<String> = cases
    .iter()
    .filter_map(|(lines, expected)| {
      let found: Vec<String> = list_mistakes(lines);
      let line: usize = 3 + lines.lines().count();
      let expected: String = format!("a.schema.ltx:{line}: [$a] {expected}");

      (found.len() != 1 || !found[0].starts_with(&expected)).then(|| format!("{lines:?}: {found:?}"))
    })
    .collect();

  assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_type_reads_the_same_in_its_short_and_its_long_form() {
  let schemas = read_clean(
    "[$a]\n\
     short = ?f32\n\
     long = { type = f32, optional = true }\n\
     short_list = $b[]\n\
     long_list = { items = $b }\n\
     [$b]\n\
     x = f32",
  );
  let schema = schemas.get("a").expect("a schema");

  assert_eq!(schema.fields["short"], schema.fields["long"]);
  assert_eq!(schema.fields["short_list"], schema.fields["long_list"]);
}
