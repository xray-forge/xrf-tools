//! Rules between schemas.

use std::ops::Bound;

use xrf_ltx::LtxValue;

use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_pattern::LtxSchemaPattern;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_rules::LtxSchemaRules;
use crate::tests::fixtures::{list_issues, read, read_clean};
use crate::value::ltx_schema_bounds::LtxSchemaBounds;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_tuple_item::LtxSchemaTupleItem;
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
      "2: [$one] x: 'on' is no schema of these files; did you mean 'one'?",
    ),
    (
      "[$one]\nx = { reference = $far }",
      "2: [$one] x: 'far' is no schema of these files",
    ),
    (
      "[$one]\nx = { values = { items = $far } }",
      "2: [$one] x: 'far' is no schema of these files",
    ),
    (
      "[$one]\n\"x.*\" = $far",
      "2: [$one] \"x.*\": 'far' is no schema of these files",
    ),
    ("[$one]\n* = $far", "2: [$one] *: 'far' is no schema of these files"),
    (
      "[$one]\nx = { enum = [a] }\nx.mapping.a = $far",
      "3: [$one] x.mapping.a: 'far' is no schema of these files",
    ),
  ]);
}

#[test]
fn a_type_must_stand_where_its_value_can_be_written() {
  check_cases(&[
    (
      "[$a]\nx = { any_of = [f32, { items = f32 }] }",
      "2: [$a] x: takes any of several types, each of which is one text",
    ),
    (
      "[$a]\n@kind = a\nx = { any_of = [section, { reference = $a }] }",
      "3: [$a] x: takes any of several types, of which one alone is a name",
    ),
    (
      "[$a]\nx = vector[]",
      "2: [$a] x: is a list, whose items are each one text without commas, or a part",
    ),
    (
      "[$a]\nx = { tuple = [f32, rgb] }",
      "2: [$a] x: is a tuple, whose values are each one text without commas",
    ),
    (
      "[$a]\nx = { keys = vector, values = f32 }",
      "2: [$a] x: is a map, whose names are each one text without commas",
    ),
    (
      "[$a]\nx = { values = { values = f32 } }",
      "2: [$a] x: is a map, whose values are each a part or stand on one line",
    ),
  ]);
}

#[test]
fn a_default_must_be_a_value_of_its_field() {
  check_cases(&[
    (
      "[$a]\nx = { type = u8, default = 300 }",
      "2: [$a] x: its default '300' is no whole number from 0 to 255",
    ),
    (
      "[$a]\nx = { type = $b, default = 10 }\n[$b]\n@value = { type = u8, maximum = 9 }",
      "2: [$a] x: its default is 10, and takes a number to 9",
    ),
    (
      "[$a]\nx = { tuple = [f32, bool], default = [1, 2] }",
      "2: [$a] x: its default '2' is neither 'true' nor 'false'",
    ),
    (
      "[$a]\nx = { type = $b, default = 1 }\n[$b]\ny = f32",
      "2: [$a] x: has a default, which goes with a value and not with fields",
    ),
    (
      "[$a]\nx = { type = string, default = [1, 2] }",
      "2: [$a] x: has a list as its default, and takes one value",
    ),
    (
      "[$a]\nx = { type = f32, default = [1] }",
      "2: [$a] x: has a list as its default, and takes one value",
    ),
    (
      "[$a]\nx = { type = string, default = { a = 1 } }",
      "2: [$a] x: has a record as its default, and takes a value",
    ),
    (
      "[$a]\nx = { any_of = [any, u8], default = [1, 2] }",
      "2: [$a] x: has a list as its default, and takes one value",
    ),
    (
      "[$a]\nx = { items = string, default = [[1]] }",
      "2: [$a] x: has a default whose items are not each one text",
    ),
  ]);
  read_clean(
    "[$a]\nx = { type = vector, default = [0, 1, 0] }\ny = { items = u8, default = [1, 2] }\n\
     z = { items = u8, default = 1 }\nw = { type = any, default = [1, 2] }",
  );
}

#[test]
fn a_schema_of_one_value_has_no_fields_and_a_kind_has_one_schema() {
  check_cases(&[
    (
      "[$a]\n@value = f32\nx = f32",
      "2: [$a] @value: describes one value, which has neither fields nor a kind",
    ),
    (
      "[$a]\n@value = f32\n@kind = a.b",
      "2: [$a] @value: describes one value, which has neither fields nor a kind",
    ),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.p = $b\n[$b]\n@value = f32\ny = f32",
      "5: [$b] @value: describes one value, which has neither fields nor a kind",
    ),
    (
      "[$a]\n@kind = k\n[$b]\n@kind = k",
      "4: [$b] @kind: 'k' is governed by $a already",
    ),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.p = $b\n[$b]\n@value = f32",
      "3: [$a] x.mapping.p: maps to $b, which describes one value and has no fields",
    ),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.q = $a",
      "3: [$a] x.mapping.q: 'q' is no word of the field",
    ),
    (
      "[$a]\n\"x\\d\" = { enum = [p] }\n\"x\\d\".mapping.p = $a",
      "2: [$a] \"x\\d\": maps its words to schemas, which only a field with a name of its own does",
    ),
  ]);
}

#[test]
fn a_schema_that_never_ends_is_refused() {
  check_cases(&[
    (
      "[$a]\n@value = { any_of = [f32, $a] }",
      "2: [$a] @value: is described by itself",
    ),
    ("[$a]\n@value = $a\nx = f32", "2: [$a] @value: is described by itself"),
    (
      "[$a]\nx = { enum = [p] }\nx.mapping.p = $a",
      "3: [$a] x.mapping.p: joins the fields of its own schema again",
    ),
    (
      "[$a]\nx = $a",
      "2: [$a] x: needs a part that needs itself, and so never ends: make it optional",
    ),
    (
      "[$a]\nx = $a[]",
      "2: [$a] x: needs a part that needs itself, and so never ends: make it optional",
    ),
  ]);
  assert_eq!(
    list_issues(&read(
      "[$a]\nx = { enum = [p], default = p }\nx.mapping.p = $b\n[$b]\ny = $a"
    )),
    [
      "a.schema.ltx:2: [$a] x: needs a part that needs itself, and so never ends: make it optional",
      "a.schema.ltx:5: [$b] y: needs a part that needs itself, and so never ends: make it optional",
    ]
  );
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
fn a_shared_value_that_is_refused_is_not_reported_again_where_it_is_used() {
  check_cases(&[
    (
      "[$a]\nx = { type = $b, default = 1 }\n[$b]\n@value = { type = u8, minimum = 300 }",
      "4: [$b] @value: has bounds that hold no u8",
    ),
    (
      "[$a]\nx = { type = $b, default = 1 }\n[$b]\n@value = { enum = [] }",
      "4: [$b] @value: lists no word",
    ),
    (
      "[$a]\nx = $b\nx.enum_descriptions.p = One.\nx.mapping.p = $c\n[$b]\n@value = { enum = [p, p] }\n[$c]\ny = f32",
      "6: [$b] @value: lists the word 'p' twice",
    ),
    (
      "[$a]\nx = { any_of = [$b, { enum = [r] }] }\nx.enum_descriptions.p = One.\nx.mapping.p = $c\n\
       [$b]\n@value = { enum = [p, p] }\n[$c]\ny = f32",
      "6: [$b] @value: lists the word 'p' twice",
    ),
    (
      "[$a]\nx = $b[]\nx.enum_descriptions.p = One.\n[$b]\n@value = { enum = [p, p] }",
      "5: [$b] @value: lists the word 'p' twice",
    ),
    (
      "[$a]\nx = { any_of = [$b, bool], default = [1, 2, 3] }\n[$b]\n\
       @value = { type = vector, minimum = 5, maximum = 1 }",
      "4: [$b] @value: has bounds that hold no vector",
    ),
    (
      "[$a]\nx = { any_of = [$b, bool] }\nx.enum_descriptions.p = One.\n[$b]\n@value = { any_of = [$b, f32] }",
      "5: [$b] @value: is described by itself",
    ),
  ]);
}

#[test]
fn a_shared_value_that_is_refused_is_not_reported_again_by_those_that_name_it() {
  let refused: &str = "[$b]\n@value = { tuple = [?f32, f32] }";
  let expected: &str = "2: [$b] @value: has an optional value in its tuple with a required one after it";

  // Whether its name stands before theirs or after makes no difference.
  for name in ["a", "c"] {
    for value in ["$b[]", "{ any_of = [$b, string] }", "{ values = { items = $b } }"] {
      check_cases(&[(
        &format!("{refused}\n[${name}]\n@value = {value}\n[$d]\nx = ${name}"),
        expected,
      )]);
    }
  }
}

#[test]
fn a_word_inside_a_value_is_described_and_only_the_whole_value_maps() {
  let schemas: LtxSchemaSet = read_clean(
    "[$a]\nlist = { items = { enum = [p, q] } }\nlist.enum_descriptions.p = One.\n\
     tuple = { tuple = [f32, $b] }\ntuple.enum_descriptions.p = One.\n\
     map = { keys = $b, values = { enum = [r] } }\nmap.enum_descriptions.p = One.\nmap.enum_descriptions.r = Two.\n\
     [$b]\n@value = { enum = [p] }\n[$child]:$a\nlist = { items = { enum = [p, r] } }",
  );

  assert_eq!(
    schemas.get("child").expect("a schema").fields["list"]
      .enum_descriptions
      .get("p")
      .map(String::as_str),
    Some("One.")
  );
  check_cases(&[(
    "[$a]\nx = { items = { enum = [p] } }\nx.mapping.p = $b\n[$b]\ny = f32",
    "3: [$a] x.mapping.p: 'p' is no word of the field",
  )]);
}

#[test]
fn a_set_filled_from_code_is_refused_what_no_file_can_write() {
  let number = |min: Bound<f64>, max: Bound<f64>| LtxSchemaType::Scalar {
    scalar: LtxSchemaScalar::U8,
    bounds: LtxSchemaBounds { min, max },
    unit: None,
  };
  let words = |words: &[&str]| LtxSchemaType::Enum(words.iter().map(ToString::to_string).collect());
  let item = |is_optional: bool| LtxSchemaTupleItem {
    value: LtxSchemaType::scalar(LtxSchemaScalar::Bool),
    is_optional,
  };
  let types: Vec<(LtxSchemaType, &str)> = vec![
    (words(&[]), "lists no word"),
    (words(&["a", "a"]), "lists the word 'a' twice"),
    (words(&[""]), "lists '', and a word neither has quotes nor needs them"),
    (
      words(&["a, b"]),
      "lists 'a, b', and a word neither has quotes nor needs them",
    ),
    (
      LtxSchemaType::AnyOf(Vec::new()),
      "takes any of several types, and lists none",
    ),
    (
      LtxSchemaType::Tuple(vec![item(true), item(false)]),
      "has an optional value in its tuple with a required one after it",
    ),
    (
      LtxSchemaType::Tuple(vec![LtxSchemaTupleItem {
        value: words(&["a"]),
        is_optional: true,
      }]),
      "has an optional value in its tuple that is no name: name its type with '@value'",
    ),
    (
      LtxSchemaType::List {
        items: Box::new(LtxSchemaType::ANY),
        min_items: Some(2),
        max_items: Some(1),
      },
      "takes a list of no length",
    ),
    (
      number(Bound::Included(2.0), Bound::Excluded(2.0)),
      "has bounds that hold no u8",
    ),
    (
      number(Bound::Included(f64::NAN), Bound::Unbounded),
      "has a bound that is no number",
    ),
    (
      LtxSchemaType::Scalar {
        scalar: LtxSchemaScalar::Bool,
        bounds: LtxSchemaBounds::UNBOUNDED,
        unit: Some(String::from("metres")),
      },
      "has bounds or a unit, which go with a type of number",
    ),
  ];

  for (value, expected) in types {
    let described: String = format!("{value:?}");

    assert_eq!(list_field_defects("x", value), [expected], "{described}");
  }

  for name in ["", "x.y", "x?", "@x", " x", "x=y"] {
    let messages: Vec<String> = list_field_defects(name, LtxSchemaType::ANY);

    assert_eq!(messages.len(), 1, "{name:?}: {messages:?}");
    assert!(
      messages[0].starts_with(&format!("'{name}' is no field name")),
      "{messages:?}"
    );
  }
}

/// Returns the messages of the defects of a set whose one field is `name` and holds a `value`.
fn list_field_defects(name: &str, value: LtxSchemaType) -> Vec<String> {
  let mut schemas: LtxSchemaSet = LtxSchemaSet::default();
  let mut schema: LtxSchema = LtxSchema::default();

  schema.fields.insert(
    String::from(name),
    LtxSchemaField::new(value, LtxSchemaPresence::Required),
  );
  schemas.insert("a", schema);

  LtxSchemaRules::check(&schemas)
    .into_iter()
    .map(|defect| defect.message)
    .collect()
}

#[test]
fn a_kind_a_default_and_a_pattern_from_code_are_refused_as_a_file_s_are() {
  let mut schemas: LtxSchemaSet = LtxSchemaSet::default();
  let mut schema: LtxSchema = LtxSchema {
    kind: Some(String::new()),
    rest: Some(LtxSchemaField::new(LtxSchemaType::ANY, LtxSchemaPresence::Required)),
    ..LtxSchema::default()
  };

  schema.fields.insert(
    String::from("x"),
    LtxSchemaField::new(
      LtxSchemaType::scalar(LtxSchemaScalar::String),
      LtxSchemaPresence::Default(LtxValue::Text(String::from("a, b"))),
    ),
  );

  for expression in ["a\"b", "c.*", "c.*"] {
    schema.patterns.push(
      LtxSchemaPattern::new(
        expression,
        LtxSchemaField::new(LtxSchemaType::ANY, LtxSchemaPresence::Optional),
      )
      .expect("a pattern"),
    );
  }

  schemas.insert("a", schema);
  schemas.insert(
    "b",
    LtxSchema {
      rest: Some(LtxSchemaField {
        description: String::from("Anything."),
        ..LtxSchemaField::new(LtxSchemaType::ANY, LtxSchemaPresence::Optional)
      }),
      ..LtxSchema::default()
    },
  );

  let defects: Vec<(String, String)> = LtxSchemaRules::check(&schemas)
    .into_iter()
    .map(|defect| (defect.declaration, defect.message))
    .collect();
  let expected: [(&str, &str); 6] = [
    ("x", "has the default 'a, b', which takes quotes"),
    (
      "\"a\"b\"",
      "is a regular expression, which stands in quotes and has none",
    ),
    ("\"c.*\"", "is declared already"),
    (
      "*",
      "describes what is written, so it is neither required nor has a default",
    ),
    ("*", "describes fields of any name, and has no description itself"),
    ("@kind", "names no kind"),
  ];

  assert_eq!(
    defects,
    expected.map(|(declaration, message)| (String::from(declaration), String::from(message)))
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

#[test]
fn a_call_is_named_by_a_field_of_the_schema_that_takes_words() {
  check_cases(&[
    (
      "[$one]\n@call = actoin\naction = { enum = [wait] }",
      "2: [$one] @call: 'actoin' is no field of the schema; did you mean 'action'?",
    ),
    (
      "[$one]\n@call = action\naction = string",
      "2: [$one] @call: names 'action', which takes no word of an 'enum'",
    ),
  ]);
}
