//! Check of a text against its type.

use crate::check::ltx_schema_match::LtxSchemaMatch;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::tests::fixtures::read_clean;

/// Checks `text` against the field `x` that `declaration` describes, beside a schema `$b` of the kind `ammo`.
fn check(declaration: &str, text: &str) -> Result<String, String> {
  let schemas: LtxSchemaSet = read_clean(&format!("[$a]\nx = {declaration}\n[$b]\n@kind = ammo\ny = f32"));
  let field = &schemas.get("a").expect("a schema").fields["x"];

  schemas.check_text(&field.value, text).map(|found| match found {
    LtxSchemaMatch::Checked => String::from("checked"),
    LtxSchemaMatch::Reference { schema, name } => format!("{schema} {name}"),
    LtxSchemaMatch::Section { name } => format!("section {name}"),
    LtxSchemaMatch::Unchecked => String::from("unchecked"),
  })
}

#[test]
fn a_text_is_checked_as_its_type_says() {
  let cases: &[(&str, &str, Result<&str, &str>)] = &[
    ("f32", "1.5", Ok("checked")),
    ("f32", "nan", Err("'nan' is no number")),
    ("f32", "1e99", Err("'1e99' is no number")),
    ("i8", "-128", Ok("checked")),
    ("i8", "128", Err("'128' is no whole number from -128 to 127")),
    ("u16", "65535", Ok("checked")),
    ("u16", "65536", Err("'65536' is no whole number from 0 to 65535")),
    ("i32", "-2147483648", Ok("checked")),
    (
      "i32",
      "2147483648",
      Err("'2147483648' is no whole number from -2147483648 to 2147483647"),
    ),
    ("u32", "-0", Err("'-0' is no whole number from 0 to 4294967295")),
    ("bool", "on", Err("'on' is neither 'true' nor 'false'")),
    ("string", "\"a, b\"", Ok("checked")),
    ("string", "\"\"", Err("is empty")),
    (
      "string",
      "a \"b\"",
      Err("has a quote that is not one of a pair around the whole text"),
    ),
    ("vector", "1, 2, 3", Ok("checked")),
    (
      "vector",
      "1, 2",
      Err("holds 2 numbers, and takes three split by commas"),
    ),
    (
      "rgb",
      "1, 2, 3, 4",
      Err("holds 4 numbers, and takes three split by commas"),
    ),
    ("rgba", "1, 2, 3, x", Err("'x' is no number")),
    ("condlist", "{+info} a, b", Ok("checked")),
    ("condlist", "", Err("is empty")),
    ("section", "wpn_ak74", Ok("section wpn_ak74")),
    ("section", "", Err("names no section")),
    ("any", "", Ok("checked")),
    ("condition", "actor.health > 1", Ok("unchecked")),
    (
      "{ type = f32, exclusive_minimum = 0 }",
      "0",
      Err("is 0, and takes a number above 0"),
    ),
    (
      "{ type = f32, exclusive_minimum = 0 }",
      "1e-60",
      Err("is 1e-60, which is stored as 0, and takes a number above 0"),
    ),
    ("{ type = f32, minimum = 0.1 }", "0.1", Ok("checked")),
    (
      "{ type = vector, maximum = 1, unit = metres }",
      "0, 2, 0",
      Err("is 0, 2, 0, and takes a number to 1 metres"),
    ),
    (
      "{ enum = [single, automatic] }",
      "singel",
      Err("'singel' is no choice; did you mean 'single'?"),
    ),
    ("{ reference = $b }", "ammo_9x18", Ok("b ammo_9x18")),
    ("{ reference = $b }", "", Err("names no ammo")),
    ("$b", "1", Err("holds fields of its own, not a value")),
  ];

  for (declaration, text, expected) in cases {
    let expected: Result<String, String> = expected.map(String::from).map_err(String::from);

    assert_eq!(check(declaration, text), expected, "{text:?} as {declaration}");
  }
}

#[test]
fn a_union_takes_a_word_before_a_name_and_a_name_before_what_the_game_checks() {
  let union: &str = "{ any_of = [condition, section, { enum = [none] }] }";

  assert_eq!(check(union, "none"), Ok(String::from("checked")));
  assert_eq!(check(union, "wpn_ak74"), Ok(String::from("section wpn_ak74")));
  assert_eq!(check(union, ""), Ok(String::from("unchecked")));
  assert_eq!(
    check("{ any_of = [f32, { enum = [auto] }] }", "man"),
    Err(String::from("'man' is none of these: f32; auto"))
  );
}

#[test]
fn a_list_and_a_tuple_are_checked_by_their_items_and_their_length() {
  let schemas: LtxSchemaSet =
    read_clean("[$a]\nlist = { items = u8, min_items = 1, max_items = 2 }\ntuple = { tuple = [f32, ?bool] }");
  let check = |field: &str, texts: &[&str]| -> Vec<String> {
    let texts: Vec<String> = texts.iter().map(ToString::to_string).collect();

    schemas
      .check_texts(&schemas.get("a").expect("a schema").fields[field].value, &texts)
      .into_iter()
      .filter_map(Result::err)
      .collect()
  };

  assert_eq!(check("list", &["1", "2"]), Vec::<String>::new());
  assert_eq!(check("list", &[]), ["holds 0, and takes at least 1"]);
  assert_eq!(
    check("list", &["1", "x", "3"]),
    ["'x' is no whole number from 0 to 255", "holds 3, and takes at most 2"]
  );
  assert_eq!(check("tuple", &["1"]), Vec::<String>::new());
  assert_eq!(check("tuple", &["1", "2"]), ["'2' is neither 'true' nor 'false'"]);
  assert_eq!(check("tuple", &[]), ["holds 0 values, and takes 1 to 2"]);
}
