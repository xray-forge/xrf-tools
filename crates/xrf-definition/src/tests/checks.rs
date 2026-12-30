//! Definitions checked against schemas.

use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading, LtxSchemaSet};

use crate::check::definition_checker::DefinitionChecker;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_key::DefinitionKey;
use crate::names::definition_kind_parts::DefinitionKindParts;
use crate::names::definition_names::DefinitionNames;
use crate::tests::fixtures::{BASE, MOD, layer};
use crate::tree::definition_tree::DefinitionTree;

/// Checks the definition `[a.one]` that holds `body` against the schema `$a` that holds `lines`, beside a schema `$b`
/// of the kind `b`. Returns its issues without their files, then its references.
fn check(lines: &str, body: &str) -> Vec<String> {
  let reading: LtxSchemaReading = read(&[&format!("[$b]\n@kind = b\n[$a]\n@kind = a\n{lines}")]);

  assert!(reading.issues.is_empty(), "{lines:?}: {:?}", reading.issues);

  check_against(&reading.schemas, body)
}

/// Reads a schema file of each of `files`.
fn read(files: &[&str]) -> LtxSchemaReading {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  for lines in files {
    reader.add_text("a.schema.ltx", &format!("{lines}\n"));
  }

  reader.read()
}

/// Checks the definition `[a.one]` that holds `body` against `schemas`, as [`check`] does.
fn check_against(schemas: &LtxSchemaSet, body: &str) -> Vec<String> {
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let tree: DefinitionTree = DefinitionTree::read(
    &[layer(&[(BASE, &format!("[a.one]\n{body}\n"))])],
    &DefinitionKindParts::from(schemas),
    &mut issues,
  );
  let key: DefinitionKey = DefinitionKey {
    kind: String::from("a"),
    name: String::from("one"),
  };
  let references = DefinitionChecker::check(schemas, &key, tree.get(&key).expect("a definition"), &mut issues);

  issues.sort();

  issues
    .iter()
    .map(|issue| {
      let severity: String = issue.severity.to_string();

      format!(
        "{} {severity}: {}: {}",
        issue.location.line,
        issue.field.as_deref().unwrap_or_default(),
        issue.message
      )
    })
    .chain(
      references
        .iter()
        .map(|used| format!("{} -> {}", used.path, used.target)),
    )
    .collect()
}

#[test]
fn a_definition_that_follows_its_schema_has_no_issue() {
  let cases: &[(&str, &str)] = &[
    ("x = f32\ny = ?f32", "x = 1"),
    ("x = { type = f32, default = 1 }\ny = f32", "y = 1"),
    ("x = f32[]", "x = [1, 2]"),
    ("x = vector", "x = [1, 2, 3]"),
    ("x = { tuple = [f32, ?bool] }", "x = 1"),
    ("x = { values = f32 }", "x.a = 1"),
    ("x = { values = { items = f32 } }", "x.a = 1, 2"),
    ("x = $c\n[$c]\ny = ?f32", ""),
    ("x = ?$c\n[$c]\ny = f32", ""),
    ("x = $c[]\n[$c]\ny = f32", "x.1.y = 2\nx.2 = { y = 3 }"),
    ("x = { values = $c }\n[$c]\ny = f32", "x.a.y = 2"),
    ("x = $c\n[$c]\n@value = { type = u8, maximum = 9 }", "x = 9"),
    ("* = any", "x = [1]\ny.z = 2"),
    ("\"wp_\\d+\" = f32\n* = bool", "wp_1 = 2\nz = true"),
    ("x = { enum = [p, q] }\nx.mapping.p = $c\n[$c]\nn = f32", "x = p\nn = 1"),
    ("x = { enum = [p, q] }\nx.mapping.p = $c\n[$c]\nn = f32", "x = q"),
    (
      "x = { enum = [p, q], default = p }\nx.mapping.p = $c\n[$c]\nn = f32",
      "n = 1",
    ),
    (
      "part = $m\n[$m]\nx = { enum = [p, q] }\nx.mapping.p = $c\n[$c]\nn = f32",
      "part.x = p\npart.n = 1",
    ),
    // A `*` that allows anything wins over a nearer one.
    (
      "x = { enum = [p] }\nx.mapping.p = $c\n* = bool\n[$c]\n* = any",
      "x = p\nn = 1",
    ),
    ("x = ?condition", "x = actor.health > 1"),
  ];

  for (lines, body) in cases {
    assert_eq!(check(lines, body), Vec::<String>::new(), "{lines:?} on {body:?}");
  }
}

#[test]
fn a_mistake_against_each_keyword_is_found_at_its_line() {
  let cases: &[(&str, &str, &[&str])] = &[
    ("x = f32", "x = a", &["2 failure: x: 'a' is no number"]),
    ("x = f32", "", &["1 failure: x: is missing"]),
    ("x = $c[]\n[$c]\ny = f32", "", &["1 failure: x: is missing"]),
    ("x = { values = f32 }", "", &["1 failure: x: is missing"]),
    (
      "x = { enum = [p], optional = true }\nx.mapping.p = $c\n[$c]\namount = f32",
      "amount = 1",
      &["2 warning: amount: nothing reads it"],
    ),
    (
      "x = { enum = [p] }\nx.mapping.p = $c\n* = any\n[$c]\n\"n\\d\" = f32",
      "x = p\nn1 = a",
      &["3 failure: n1: 'a' is no number"],
    ),
    (
      "x = f32",
      "x = [1]",
      &["2 failure: x: holds one value, not a list; a text that starts with a bracket takes quotes"],
    ),
    (
      "xy = f32",
      "xy = 1\nyx = 1",
      &["3 warning: yx: nothing reads it; did you mean 'xy'?"],
    ),
    (
      "x = { type = f32, exclusive_minimum = 1, unit = metres }",
      "x = 1",
      &["2 failure: x: is 1, and takes a number above 1 metres"],
    ),
    (
      "x = { items = f32, min_items = 2 }",
      "x = a",
      &[
        "2 failure: x: 'a' is no number",
        "2 failure: x: holds 1, and takes at least 2",
      ],
    ),
    (
      "x = { tuple = [f32, bool] }",
      "x = 1",
      &["2 failure: x: holds 1 values, and takes 2"],
    ),
    ("x = { values = f32 }", "x.a = b", &["2 failure: x.a: 'b' is no number"]),
    (
      "x = { keys = { enum = [ab] }, values = f32 }",
      "x.ba = 1",
      &["2 failure: x.ba: 'ba' is no choice; did you mean 'ab'?"],
    ),
    (
      "x = { keys = { enum = [ab] }, values = $c }\n[$c]\ny = f32",
      "x.ba.y = 1",
      &["2 failure: x.ba: 'ba' is no choice; did you mean 'ab'?"],
    ),
    (
      "x = { enum = [p, q] }\nx.mapping.p = $c\n[$c]\namount = f32",
      "x = p\namuont = 1",
      &[
        "1 failure: amount: is missing",
        "3 warning: amuont: nothing reads it; did you mean 'amount'?",
      ],
    ),
    (
      "x = { enum = [p, q] }\nx.mapping.p = $c\n[$c]\nn = f32",
      "x = r\nm = 1",
      &["2 failure: x: 'r' is no choice; did you mean 'p'?"],
    ),
    (
      "x = $c\n[$c]:$d\ny = bool\n[$d]\ny = f32\nn = f32",
      "x = { y = 1 }",
      &[
        "2 failure: x.y: '1' is neither 'true' nor 'false'",
        "2 failure: x.n: is missing",
      ],
    ),
    (
      "x = { items = $c, min_items = 2 }\n[$c]\ny = f32",
      "x.1.y = a",
      &[
        "2 failure: x: holds 1, and takes at least 2",
        "2 failure: x.1.y: 'a' is no number",
      ],
    ),
    (
      "\"wp_\\d+\" = f32\n* = bool",
      "wp_1 = true\nz = 2",
      &[
        "2 failure: wp_1: 'true' is no number",
        "3 failure: z: '2' is neither 'true' nor 'false'",
      ],
    ),
    (
      "x = section",
      "x = wpn_ak74",
      &["2 failure: x: names the section 'wpn_ak74', and definitions have none: its schema needs a reference"],
    ),
    (
      "x = { reference = $c }\n[$c]\ny = f32",
      "x = d",
      &["2 failure: x: names a $c, and definitions have none: that schema needs '@kind'"],
    ),
    // Where a word should stand is something else, so neither the default nor any other word joins its fields.
    (
      "x = { enum = [p, q], default = p }\nx.mapping.p = $c\n[$c]\nn = f32",
      "x.y = 1\nm = 1",
      &["2 failure: x: holds one value, not fields of its own"],
    ),
    (
      "x = { enum = [p, q], default = p }\nx.mapping.p = $c\n[$c]\nn = f32",
      "x = [p, q]\nm = 1",
      &["2 failure: x: holds one value, not a list; a text that starts with a bracket takes quotes"],
    ),
    (
      "x = { any_of = [{ enum = [p, q] }, condition] }\nx.mapping.p = $c\n[$c]\nn = f32",
      "x = [p, q]\nn = 1",
      &["2 failure: x: holds one value, not a list; a text that starts with a bracket takes quotes"],
    ),
    // The part's own field stands in place of a joined one, with its words.
    (
      "x = { enum = [p] }\nx.mapping.p = $c\ny = string\n\
       [$c]\ny = { enum = [q] }\ny.mapping.q = $d\n[$d]\namount = f32",
      "x = p\ny = q\nother = 1",
      &["4 warning: other: nothing reads it"],
    ),
  ];

  for (lines, body, expected) in cases {
    assert_eq!(check(lines, body), *expected, "{lines:?} on {body:?}");
  }
}

#[test]
fn a_field_in_another_shape_is_told_how_to_write_it() {
  let schema: &str = "value = ?f32\nlist = ?f32[]\npart = ?$c\nrecords = ?$c[]\n\
                      parts = { values = $c, optional = true }\nvalues = { values = f32, optional = true }\n\
                      by_name = { keys = { reference = $b }, values = f32, optional = true }\n[$c]\ny = ?f32";
  let cases: &[(&str, &str)] = &[
    ("value.y = 1", "value: holds one value, not fields of its own"),
    ("list.y = 1", "list: is a list on one line, split by commas"),
    ("part = 1", "part: holds fields of its own, not a value"),
    (
      "records = 1",
      "records: is a list of records, each numbered: write its fields under 1, 2, 3",
    ),
    (
      "records.1 = 1",
      "records: is a list of records, each holding fields of its own, not a value",
    ),
    (
      "records.y.y = 1",
      "records.y: is a record of a list, which is named by its number: write 1, 2, 3",
    ),
    (
      "parts = 1",
      "parts: holds parts, each under a name of its own, not a value",
    ),
    ("parts.y = 1", "parts.y: holds fields of its own, not a value"),
    (
      "parts.1.y = 1",
      "parts.1: is a part under a name of its own, which is no number",
    ),
    (
      "values = 1",
      "values: holds values, each under a name of its own, not one",
    ),
    (
      "by_name = 1",
      "by_name: holds values, each under the name of a definition, not one",
    ),
  ];

  for (body, expected) in cases {
    assert_eq!(check(schema, body), [format!("2 failure: {expected}")], "{body:?}");
  }
}

#[test]
fn a_reference_is_returned_wherever_it_stands() {
  assert_eq!(
    check(
      "x = { reference = $b }\n\
       y = { items = { reference = $b } }\n\
       z = { keys = { reference = $b }, values = f32 }\n\
       w = { any_of = [{ enum = [none] }, { reference = $b }] }\n\
       v = { any_of = [{ enum = [none] }, { reference = $b }] }",
      "x = c\ny = d, e\nz.f.g = 1\nw = h\nv = none",
    ),
    ["x -> b.c", "y -> b.d", "y -> b.e", "z.f.g -> b.f.g", "w -> b.h"]
  );
}

#[test]
fn a_mistake_in_a_schema_is_not_repeated_for_what_it_describes() {
  let cases: &[(&[&str], &str)] = &[
    // The part's schema, its kind or its header is lost, whole or with its file.
    (&["[$a]\n@kind = a\nx = $c", "[$c"], "x = 1"),
    (&["[$a]\n@kind = a\nx = $c[]", "[$c"], "x.1.y = 1"),
    (&["[$a]\n@kind = a\nx = { reference = $c }", "[$c"], "x = d"),
    (&["[$a]\n@kind = a\nx = $d\n[$c]\ny = f32"], "[a.one.x]\ny = 1"),
    (&["[$a]\n@knid = a"], "x = 1"),
    (&["[a]\n@kind = a"], "x = 1"),
    // The fields that a word joins are unknown.
    (
      &["[$a]\n@kind = a\nx = { enum = [p] }\nx.mapping.p = $c", "[$c"],
      "x = p\nn = 1",
    ),
    (
      &["[$a]\n@kind = a\nx = { enum = [p] }\nx.mapping.q = $a"],
      "x = p\nn = 1",
    ),
    (
      &["[$a]\n@kind = a\nx = { enum = [p] }\nx.maping.p = $a"],
      "x = p\nn = 1",
    ),
    (
      &["[$a]\n@kind = a\nx = { enun = [p] }\nx.mapping.p = $a"],
      "x = p\nn = 1",
    ),
    (
      &["[$a]\n@kind = a\n* = bool\nx = { enum = [p] }\nx.maping.p = $c\n[$c]\nn = f32"],
      "x = p\nn = 1",
    ),
    (&["[$a]\n@kind = a\nx = { reference = $c }\n[$c]\n@knid = c"], "x = d"),
    (&["[$a]\ny = f32\n[$a]\n@kind = a\nx = f32"], "x = 1"),
    (&["[$a]\n@kind = a\n@value = f32"], "x = 1"),
  ];

  for (files, body) in cases {
    let reading: LtxSchemaReading = read(files);

    assert_eq!(reading.issues.len(), 1, "{files:?}: {:?}", reading.issues);
    assert_eq!(check_against(&reading.schemas, body), Vec::<String>::new(), "{files:?}");
  }
}

#[test]
fn a_reference_to_nothing_is_reported_where_it_stands() {
  let schemas: LtxSchemaSet = read(&["[$a]\n@kind = a\nx = { reference = $a }"]).schemas;
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let tree: DefinitionTree = DefinitionTree::read(
    &[layer(&[(BASE, "[a.one]\nx = two\n[a.two]\nx = onne\n")])],
    &DefinitionKindParts::from(&schemas),
    &mut issues,
  );

  for (name, entry) in tree.list_kind("a") {
    let key: DefinitionKey = DefinitionKey {
      kind: String::from("a"),
      name: String::from(name),
    };
    let references = DefinitionChecker::check(&schemas, &key, entry, &mut issues);

    tree.check_references(&references, &DefinitionNames::default(), &mut issues);
  }

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<String>>(),
    ["base.ltx:4: failure: [a.two] x: nothing declares [a.onne]; did you mean 'one'?"]
  );
}

#[test]
fn a_reference_is_looked_up_among_the_names_read_apart_and_not_in_a_tree_that_lost_a_file() {
  let schemas: LtxSchemaSet = read(&["[$a]\n@kind = a\nx = { reference = $a }"]).schemas;
  let find = |files: &[(&str, &str)], others: &DefinitionNames| -> Vec<String> {
    let mut issues: DefinitionIssues = DefinitionIssues::default();
    let tree: DefinitionTree = DefinitionTree::read(&[layer(files)], &DefinitionKindParts::from(&schemas), &mut issues);
    let mut found: DefinitionIssues = DefinitionIssues::default();
    let key: DefinitionKey = DefinitionKey {
      kind: String::from("a"),
      name: String::from("one"),
    };
    let references = DefinitionChecker::check(&schemas, &key, tree.get(&key).expect("a definition"), &mut found);

    tree.check_references(&references, others, &mut found);

    found.iter().map(ToString::to_string).collect()
  };
  let one: (&str, &str) = (BASE, "[a.one]\nx = far\n");
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let others: DefinitionNames = DefinitionTree::read(
    &[layer(&[(BASE, "[a.far]\n")])],
    &DefinitionKindParts::from(&schemas),
    &mut issues,
  )
  .collect_names();

  assert_eq!(
    find(&[one], &DefinitionNames::default()),
    ["base.ltx:2: failure: [a.one] x: nothing declares [a.far]"]
  );
  assert_eq!(find(&[one], &others), Vec::<String>::new());
  assert_eq!(
    find(&[one, ("lost.ltx", "[a.far")], &DefinitionNames::default()),
    Vec::<String>::new()
  );
}

#[test]
fn a_field_that_a_patch_takes_away_is_missing_at_the_patch() {
  let schemas: LtxSchemaSet = read(&["[$a]\n@kind = a\nx = f32"]).schemas;
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let tree: DefinitionTree = DefinitionTree::read(
    &[layer(&[(BASE, "[a.one]\nx = 1\n")]), layer(&[(MOD, "![a.one]\n!x\n")])],
    &DefinitionKindParts::from(&schemas),
    &mut issues,
  );
  let key: DefinitionKey = DefinitionKey {
    kind: String::from("a"),
    name: String::from("one"),
  };

  DefinitionChecker::check(&schemas, &key, tree.get(&key).expect("a definition"), &mut issues);

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<String>>(),
    ["mod.ltx:2: failure: [a.one] x: is missing, as this line takes it away"]
  );
}

#[test]
fn a_kind_without_a_schema_is_reported_at_its_header() {
  let schemas = LtxSchemaReader::default().read().schemas;
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let tree: DefinitionTree = DefinitionTree::read(
    &[layer(&[(BASE, "[a.one]\nx = 1\n")])],
    &DefinitionKindParts::from(&schemas),
    &mut issues,
  );
  let key: DefinitionKey = DefinitionKey {
    kind: String::from("a"),
    name: String::from("one"),
  };

  DefinitionChecker::check(&schemas, &key, tree.get(&key).expect("a definition"), &mut issues);

  assert_eq!(
    issues.iter().map(ToString::to_string).collect::<Vec<String>>(),
    ["base.ltx:1: failure: [a.one]: no schema governs the kind 'a'"]
  );
}

#[test]
fn schemas_joined_along_many_ways_are_joined_once() {
  let mut lines: String = String::from("x = f32\nw = { enum = [p], default = p }\nw.mapping.p = $j0\n");

  for level in 0..60 {
    let next: usize = level + 1;

    lines += &format!("[$j{level}]\n");

    for name in ["l", "r"] {
      lines += &format!("{name}{level} = {{ enum = [p], default = p }}\n{name}{level}.mapping.p = $j{next}\n");
    }
  }

  assert_eq!(
    check(&format!("{lines}[$j60]\nlast = f32"), "x = 1"),
    ["1 failure: last: is missing"]
  );
}
