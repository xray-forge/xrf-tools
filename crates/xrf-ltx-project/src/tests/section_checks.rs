//! Check of config sections against schemas.

use xrf_error::XrfResult;
use xrf_ltx::{Ltx, Section};
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading};

use crate::schema::ltx_section_check::LtxSectionCheck;
use crate::schema::ltx_section_checker::LtxSectionChecker;

/// Reads one schema file of `lines` below its dialect.
fn read(lines: &str) -> LtxSchemaReading {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("a.schema.ltx", &format!("@dialect = 1\n{lines}\n"));

  reader.read()
}

/// Checks every section of `config` against `reading`. Returns a line for each issue, and for each section without a
/// schema.
fn check(reading: &LtxSchemaReading, config: &str) -> Vec<String> {
  let ltx: Ltx = Ltx::read_from_str(config)
    .and_then(Ltx::into_inherited)
    .expect("a config");
  let checker: LtxSectionChecker<'_> = LtxSectionChecker::new(&reading.schemas, &ltx);

  ltx
    .iter()
    .flat_map(|(name, section)| match checker.check(name, section) {
      Some(check) => check
        .issues
        .into_iter()
        .map(|issue| match issue.field {
          Some(field) => format!("[{name}] {field}: {}", issue.message),
          None => format!("[{name}] {}", issue.message),
        })
        .collect(),
      None => vec![format!("[{name}] takes no schema")],
    })
    .collect()
}

/// Checks a section of the lines `fields` against a schema of the lines `declared`.
fn check_fields(declared: &str, fields: &str) -> Vec<String> {
  let reading: LtxSchemaReading = read(&format!("[$a]\n{declared}"));

  assert!(reading.issues.is_empty(), "{declared:?}: {:?}", reading.issues);

  check(&reading, &format!("[a@x]\n{fields}\n"))
}

#[test]
fn a_section_takes_the_schema_it_names_then_the_one_of_its_name() {
  let reading: LtxSchemaReading = read("[$a]\nx = f32\n[$b]\ny = f32\n[$weapon]\nz = f32");

  assert_eq!(
    check(
      &reading,
      "[plain]\nq = 1\n[a]\nq = 1\n[a@one]\n[none@one]\n\
       [named]\n$schema = $b\n[a@two]\n$schema = $b\n[child]:named\n[a@three]:named\n\
       [folded]\n$schema = $B\n[A@four]\n[bare]\n$schema = b\n[unknown]\n$schema = $weapn\n",
    ),
    [
      "[plain] takes no schema",
      "[a] takes no schema",
      "[a@one] x: is missing",
      "[none@one] takes no schema",
      "[named] y: is missing",
      "[a@two] y: is missing",
      "[child] y: is missing",
      "[a@three] y: is missing",
      "[folded] y: is missing",
      "[a@four] x: is missing",
      "[bare] names the schema 'b', and the name of a schema starts with '$'",
      "[unknown] names the schema '$weapn', which no file declares; did you mean '$weapon'?",
    ]
  );
}

#[test]
fn a_schema_that_may_be_lost_with_its_file_is_not_reported_where_it_is_named() {
  let reading: LtxSchemaReading = read("[$a]\nx = f32\n[$b");

  assert_eq!(reading.issues.len(), 1);
  assert_eq!(check(&reading, "[one]\n$schema = $b\n"), ["[one] takes no schema"]);
}

#[test]
fn a_value_that_fits_its_field_is_no_issue() {
  let cases: &[(&str, &str)] = &[
    ("x = f32\n$npc = ?bool", "x = 1.5\n$npc = true"),
    ("x = ?f32\ny = { type = u8, default = 1 }", ""),
    ("x = any", "x ="),
    ("x = { any_of = [section, { enum = [none] }] }", "x = none"),
    ("x = section", "x = a@x"),
    ("x = vector", "x = 1, 2,3"),
    ("x = condlist", "x = {+info} on, off"),
    ("x = f32[]", "x = 1, , 2,"),
    ("x = { tuple = [f32, ?string, ?f32] }", "x = 1,, 2"),
    ("x = { tuple = [f32, ?string] }", "x = 1"),
    ("x = { enum = [p, q] }\nx.mapping.p = $b\n[$b]\ny = f32", "x = p\ny = 1"),
    ("* = f32", "ammo_5.45x39_fmj = 1"),
    // An optional text may be written empty.
    ("x = ?string\ny = ?f32[]", "x = \"\"\ny = \"\""),
    (
      "x = ?string\ny = ?section\nz = ?condlist\nw = ?f32[]",
      "x =\ny =\nz =\nw =",
    ),
    ("x = { any_of = [section, { enum = [none] }], optional = true }", "x ="),
  ];

  for (declared, fields) in cases {
    assert_eq!(
      check_fields(declared, fields),
      Vec::<String>::new(),
      "{declared:?} on {fields:?}"
    );
  }
}

#[test]
fn a_mistake_is_reported_at_its_field() {
  let cases: &[(&str, &str, &[&str])] = &[
    ("cost = u32", "", &["cost: is missing"]),
    (
      "cost = u32",
      "cost = 1\ncots = 2",
      &["cots: is not in the schema; did you mean 'cost'?"],
    ),
    ("x = u8", "x = 300", &["x: '300' is no whole number from 0 to 255"]),
    (
      "x = section",
      "x = b",
      &["x: names the section 'b', which the config does not have"],
    ),
    (
      "x = section[]",
      "x = a@x, b",
      &["x: names the section 'b', which the config does not have"],
    ),
    ("x = f32[]", "x = , ,", &["x: is empty"]),
    (
      "x = f32[]",
      "x = 1, a, b",
      &["x: 'a' is no number", "x: 'b' is no number"],
    ),
    (
      "x = { tuple = [f32, f32] }",
      "x = 1",
      &["x: holds 1 values, and takes 2"],
    ),
    ("x = { tuple = [f32, f32] }", "x = 1,", &["x: '' is no number"]),
    (
      "x = { tuple = [?f32, ?f32] }",
      "x = ,,",
      &["x: holds 3 values, and takes 0 to 2"],
    ),
    (
      "x = string\ny = section",
      "x =\ny =",
      &["x: is empty", "y: names no section"],
    ),
    ("x = { tuple = [f32, f32] }", "x =", &["x: is empty"]),
    ("* = string", "z =", &["z: is empty"]),
    ("* = f32[]", "z =", &["z: is empty"]),
    ("\"p_.*\" = section", "p_1 =", &["p_1: names no section"]),
    // The engine reads an empty number as 0.
    ("x = ?f32", "x =", &["x: '' is no number"]),
    (
      "x = { enum = [p, q] }\nx.mapping.p = $b\n[$b]\ny = f32",
      "x = p",
      &["y: is missing"],
    ),
    (
      "x = { enum = [p, q] }\nx.mapping.p = $b\n[$b]\ny = f32",
      "x = r\ny = 1",
      &["x: 'r' is no choice; did you mean 'p'?"],
    ),
    (
      "x = { reference = $b }\n[$b]\n@kind = b",
      "x = c",
      &["x: names a $b, and a config has sections alone: its schema needs the type 'section'"],
    ),
    (
      "x = $b\n[$b]\ny = f32",
      "x = 1",
      &["x: holds fields of its own, not a value"],
    ),
  ];

  for (declared, fields, expected) in cases {
    let expected: Vec<String> = expected.iter().map(|issue| format!("[a@x] {issue}")).collect();

    assert_eq!(check_fields(declared, fields), expected, "{declared:?} on {fields:?}");
  }
}

#[test]
fn the_fields_that_a_schema_describes_are_listed() -> XrfResult {
  let reading: LtxSchemaReading = read("[$a]\nx = f32\n\"y_\\d\" = f32");
  let ltx: Ltx = Ltx::read_from_str("[a@x]\ny_1 = 1\nother = 1\nx = 1\n$schema = $a\n")?;
  let section: &Section = ltx.section("a@x").expect("a section");
  let check: LtxSectionCheck<'_> = LtxSectionChecker::new(&reading.schemas, &ltx)
    .check("a@x", section)
    .expect("a schema");

  assert_eq!(check.checked_fields, ["y_1", "x"]);
  assert_eq!(check.issues.len(), 1);

  Ok(())
}
