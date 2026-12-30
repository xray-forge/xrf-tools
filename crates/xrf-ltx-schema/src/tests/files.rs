//! Files, headers and inheritance.

use xrf_ltx::LtxValue;

use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::read::declaration::ltx_schema_builder::LtxSchemaBuilder;
use crate::read::ltx_schema_reader::LtxSchemaReader;
use crate::read::ltx_schema_reading::LtxSchemaReading;
use crate::tests::fixtures::{list_issues, read, read_clean, read_files};
use crate::value::ltx_schema_scalar::LtxSchemaScalar;
use crate::value::ltx_schema_type::LtxSchemaType;

#[test]
fn a_schema_holds_what_its_lines_say() {
  let schemas = read_clean(
    "[$weapon]\n\
     @kind = weapon\n\
     @description = \"Something that fires; or \"cuts\".\"\n\
     magazine_size = { type = u16, minimum = 1, default = 30 }\n\
     magazine_size.description = \"Rounds in a full magazine.\"\n\
     fire = ?$Weapon.Fire\n\
     \"bone_\\d+\" = f32\n\
     [$weapon.fire]\n\
     mode = { enum = [single, automatic] }\n\
     mode.enum_descriptions.single = \"One round.\"",
  );
  let weapon: &LtxSchema = schemas.find_kind("weapon").expect("a weapon");

  assert_eq!(weapon.description, "Something that fires; or \"cuts\".");
  assert_eq!(weapon.fields["magazine_size"].description, "Rounds in a full magazine.");
  assert_eq!(
    weapon.fields["magazine_size"].presence,
    LtxSchemaPresence::Default(LtxValue::Text(String::from("30")))
  );
  assert_eq!(weapon.fields["fire"].presence, LtxSchemaPresence::Optional);
  assert!(schemas.join_fields(weapon, |_| None).find("bone_12").is_some());
  assert!(schemas.join_fields(weapon, |_| None).find("bone_12_left").is_none());

  let part: &LtxSchema = schemas.find_part(&weapon.fields["fire"].value).expect("a part");

  assert_eq!(part.fields["mode"].value.to_string(), "single, automatic");
  assert_eq!(part.fields["mode"].enum_descriptions["single"], "One round.");
}

#[test]
fn a_field_describes_the_words_of_a_shared_value() {
  let schemas: LtxSchemaSet = read_clean(
    "[$a]\nx = $mode\nx.enum_descriptions.p = One.\n[$b]:$a\nx = { enum = [q] }\n[$mode]\n@value = { enum = [p] }",
  );

  assert_eq!(
    schemas.get("a").expect("a schema").fields["x"].enum_descriptions["p"],
    "One."
  );
  assert!(
    schemas.get("b").expect("a schema").fields["x"]
      .enum_descriptions
      .is_empty()
  );
}

#[test]
fn sets_that_say_the_same_are_equal() {
  let lines: &str = "[$a]\n\"x\\d\" = f32\ny = { enum = [p], default = p }\ny.mapping.p = $b\n[$b]\nz = u8";

  assert_eq!(read_clean(lines), read_clean(lines));

  for (old, new) in [
    ("x\\d", "x\\w"),
    ("f32", "u8"),
    ("default = p", "optional = true"),
    ("$b]", "$b]\n@kind = b"),
  ] {
    assert_ne!(read_clean(lines), read_clean(&lines.replace(old, new)), "{new}");
  }
}

#[test]
fn a_child_replaces_the_lines_of_its_parents_and_a_later_parent_those_of_an_earlier_one() {
  let schemas = read_clean(
    "[$child]:$first,$second\n\
     own = bool\n\
     [$first]\n\
     @kind = first\n\
     * = any\n\
     own = f32\n\
     shared = f32\n\
     [$second]\n\
     shared = u8",
  );
  let child: &LtxSchema = schemas.get("child").expect("a child");

  assert_eq!(child.fields["own"].value, LtxSchemaType::scalar(LtxSchemaScalar::Bool));
  assert_eq!(child.fields["shared"].value, LtxSchemaType::scalar(LtxSchemaScalar::U8));
  // Lines about the parent itself are not the child's.
  assert_eq!(child.kind, None);
  assert!(child.rest.is_none());
}

#[test]
fn a_parent_named_twice_leaves_the_others_their_lines() {
  let schemas: LtxSchemaSet = read_clean("[$a]:$b,$b,$c\nx = f32\n[$b]\ny = f32\n[$c]\nz = f32");
  let schema: &LtxSchema = schemas.get("a").expect("a schema");

  assert_eq!(schema.fields.keys().collect::<Vec<_>>(), ["y", "z", "x"]);
}

#[test]
fn schemas_of_several_files_name_each_other() {
  let reading: LtxSchemaReading = read_files(&[
    ("a.schema.ltx", "[$a]:$b\nx = $c\n"),
    ("b.schema.ltx", "[$b]\ny = f32\n[$c]\nz = f32\n"),
  ]);

  assert_eq!(list_issues(&reading), Vec::<String>::new());
  assert_eq!(reading.schemas.get("a").expect("a schema").fields.len(), 2);
}

#[test]
fn a_file_that_does_not_read_is_reported_once_and_not_for_the_schemas_it_may_hold() {
  let broken: [(&str, &str); 2] = [
    ("[$b", "b.schema.ltx:1: "),
    (
      "x = f32\n",
      "b.schema.ltx:1: 'x' stands before any header, so it belongs to no schema",
    ),
  ];

  for (text, expected) in broken {
    let reading: LtxSchemaReading = read_files(&[("a.schema.ltx", "[$a]\nx = $b\n"), ("b.schema.ltx", text)]);
    let issues: Vec<String> = list_issues(&reading);

    assert!(!reading.schemas.is_complete(), "{text:?}");
    assert_eq!(issues.len(), 1, "{text:?}: {issues:?}");
    assert!(issues[0].starts_with(expected), "{text:?}: {issues:?}");
  }
}

#[test]
fn a_header_or_a_line_that_a_schema_cannot_have_is_refused_and_the_rest_is_read() {
  let reading: LtxSchemaReading = read(
    "#include \"b.schema.ltx\"\n\
     [weapon]\n\
     skipped = f23\n\
     ![$a]\n\
     [$a]\n\
     x = f32\n\
     x = u8\n\
     !y\n\
     [$A]\n\
     z = f32\n\
     [$c]:a\n\
     [$d]=:$a",
  );

  assert_eq!(
    list_issues(&reading),
    [
      "a.schema.ltx:1: a schema file includes no other: all of them are read together",
      "a.schema.ltx:2: [weapon] is no schema: its header is '[$name]'",
      "a.schema.ltx:4: ![$a] is no schema: its header is '[$name]'",
      "a.schema.ltx:7: [$a] x: is written already, on line 6",
      "a.schema.ltx:8: [$a] !y: changes another line, which a schema file does not",
      "a.schema.ltx:9: [$a] is declared already, at a.schema.ltx:5",
      "a.schema.ltx:11: [$c] inherits 'a', and the name of a schema starts with '$'",
      "a.schema.ltx:12: [$d]: '=:$a' stands after the bracket, where nothing reads it",
    ]
  );
}

#[test]
fn a_line_written_twice_takes_any_value() {
  let reading: LtxSchemaReading = read(
    "[$a]\nx = { enum = [p] }\nx = u8\nx.mapping.p = $b\n\"y.*\" = f32\n\"y.*\" = u8\n\
     [$b]\n* = f32\n* = u8\n[$c]\n@value = f32\n@value = u8\n\
     [$d]\nx = { enum = [p] }\nx.mapping.p = $b\nx.mapping.p = $e\n[$e]\ny = f32",
  );
  let find = |schema: &str, name: &str| {
    let schema: &LtxSchema = reading.schemas.get(schema).expect("a schema");

    reading.schemas.join_fields(schema, |_| None).find(name).cloned()
  };

  assert_eq!(reading.issues.len(), 5, "{:?}", list_issues(&reading));

  for (schema, name) in [("a", "x"), ("a", "y1"), ("a", "joined"), ("b", "z"), ("d", "joined")] {
    assert_eq!(
      find(schema, name),
      Some(LtxSchemaBuilder::create_any()),
      "{schema} {name}"
    );
  }

  assert_eq!(
    reading.schemas.get("c").expect("a schema").value,
    Some(LtxSchemaType::ANY)
  );
}

#[test]
fn an_inherited_mistake_is_reported_once_where_it_is_written() {
  let reading: LtxSchemaReading = read("[$a]\nx = f23\ny = $nothing\n[$b]:$a\n[$c]:$b");

  assert_eq!(
    list_issues(&reading),
    [
      "a.schema.ltx:2: [$a] x: 'f23' is no type; did you mean 'f32'?",
      "a.schema.ltx:3: [$a] y: 'nothing' is no schema of these files",
    ]
  );
}

#[test]
fn a_word_that_a_nearer_schema_no_longer_takes_is_no_mistake() {
  let schemas = read_clean(
    "[$a]\n\
     x = { enum = [p, q] }\n\
     x.enum_descriptions.p = One.\n\
     x.mapping.p = $c\n\
     x.mapping.q = $c\n\
     [$b]:$a\n\
     x = { enum = [q] }\n\
     [$grandchild]:$b\n\
     [$both]:$a,$b\n\
     [$c]\n\
     y = f32",
  );

  for name in ["b", "grandchild", "both"] {
    let field = &schemas.get(name).expect("a schema").fields["x"];

    assert_eq!(field.value.to_string(), "q");
    assert_eq!(field.mapping.keys().collect::<Vec<_>>(), ["q"]);
  }
}

#[test]
fn a_parent_in_a_file_that_does_not_read_is_reported_once() {
  let reading: LtxSchemaReading =
    read_files(&[("a.schema.ltx", "\u{feff}[$a]:$b\nx = f32\n"), ("b.schema.ltx", "[$b")]);

  assert_eq!(reading.issues.len(), 1, "{:?}", list_issues(&reading));
  assert!(is_any_field_allowed(&reading.schemas, "a"));
}

#[test]
fn a_loop_or_a_gap_among_the_parents_is_reported_and_any_field_allowed() {
  let reading: LtxSchemaReading = read("[$a]:$b\nx = f32\n[$b]:$a\ny = f32\n[$c]:$bb\nz = f32");

  assert_eq!(
    list_issues(&reading),
    [
      "a.schema.ltx:1: [$a] inherits itself",
      "a.schema.ltx:3: [$b] inherits itself",
      "a.schema.ltx:5: [$c] 'bb' is no schema of these files; did you mean 'b'?",
    ]
  );
  assert!(
    reading
      .schemas
      .iter()
      .all(|(name, _)| is_any_field_allowed(&reading.schemas, name))
  );
}

#[test]
fn a_line_that_does_not_read_takes_any_value() {
  let reading: LtxSchemaReading = read("[$a]\nx = f23\n@value = f23\n[$b]\nx = $c[]\n[$c]\n@value = vector");

  assert_eq!(reading.issues.len(), 4, "{:?}", list_issues(&reading));

  for name in ["a", "b"] {
    let field = &reading.schemas.get(name).expect("a schema").fields["x"];

    assert_eq!(field.value, LtxSchemaType::ANY);
    assert_eq!(field.presence, LtxSchemaPresence::Optional);
  }
}

#[test]
fn a_schema_below_a_loop_takes_the_lines_that_its_parents_write_themselves() {
  let reading: LtxSchemaReading = read(
    "[$a]:$b\nx = f32\n\
     [$b]:$a,$base\ny = f32\n\
     [$base]\nz = f32\n\
     [$child]:$b,$base\nw = f32",
  );

  assert_eq!(
    list_issues(&reading),
    [
      "a.schema.ltx:1: [$a] inherits itself",
      "a.schema.ltx:3: [$b] inherits itself"
    ]
  );
  assert_eq!(
    reading
      .schemas
      .get("child")
      .expect("a schema")
      .fields
      .keys()
      .collect::<Vec<_>>(),
    ["y", "z", "w"]
  );
}

/// Returns whether the schema `name` allows a field that nothing declares.
fn is_any_field_allowed(schemas: &LtxSchemaSet, name: &str) -> bool {
  let schema: &LtxSchema = schemas.get(name).expect("a schema");

  schemas.join_fields(schema, |_| None).find("undeclared").is_some()
}

#[test]
fn a_file_that_cannot_be_read_is_an_issue_and_may_hold_what_seems_missing() {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_unreadable("b.schema.ltx", "is gone");
  reader.add_text("a.schema.ltx", "[$a]:$b\n");

  let reading: LtxSchemaReading = reader.read();

  assert_eq!(reading.issues.len(), 1, "{:?}", reading.issues);
  assert_eq!(reading.issues[0].to_string(), "b.schema.ltx: is gone");
  assert!(!reading.schemas.is_complete());
}
