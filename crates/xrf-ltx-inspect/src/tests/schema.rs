//! Schema reports of resolved sections.

use xrf_error::XrfResult;
use xrf_ltx::LtxResolution;
use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading};

use crate::ltx_root_reader::LtxRootReader;
use crate::resolved::LtxResolvedFieldOrigin;
use crate::schema::{LtxSchemaBindingState, LtxSchemaFieldDeclaration, LtxSchemaFieldReport, LtxSectionSchemaReport};
use crate::tests::ltx_map_source::LtxMapSource;

fn read_schemas(declared: &str) -> LtxSchemaReading {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("a.schema.ltx", declared);
  reader.read()
}

/// Reports the section `name` of `config` against the schemas of the lines `declared`.
fn report(declared: &str, config: &str, name: &str) -> XrfResult<LtxSectionSchemaReport> {
  let reading: LtxSchemaReading = read_schemas(declared);

  assert!(reading.issues.is_empty(), "{:?}", reading.issues);

  report_against(&reading, config, name)
}

fn report_against(reading: &LtxSchemaReading, config: &str, name: &str) -> XrfResult<LtxSectionSchemaReport> {
  let source: LtxMapSource = LtxMapSource::new(&[("system.ltx", config)]);
  let resolution: LtxResolution = source.resolve("system.ltx")?;

  Ok(
    LtxRootReader::new("system.ltx", "ltx", &resolution, &source)
      .with_schemas(&reading.schemas)
      .read_section_schema(name)
      .expect("the root to hold the section"),
  )
}

/// Describes a row as `name: type = value (issues)`, with `?` before an optional type and `*` after one of a pattern.
fn describe(field: &LtxSchemaFieldReport) -> String {
  let declared: String = field.declared.as_ref().map_or_else(
    || String::from("none"),
    |declared| {
      format!(
        "{}{}{}",
        if declared.is_optional { "?" } else { "" },
        declared.data_type,
        if declared.is_by_pattern { "*" } else { "" }
      )
    },
  );
  let value: &str = field.resolved.as_ref().map_or("-", |resolved| resolved.value.as_str());

  format!("{}: {declared} = {value} ({})", field.name, field.issues.join("; "))
}

fn describe_fields(report: &LtxSectionSchemaReport) -> Vec<String> {
  report.fields.iter().map(describe).collect()
}

#[test]
fn a_section_is_judged_by_the_schema_it_inherits_and_each_field_carries_its_issues() -> XrfResult {
  let report: LtxSectionSchemaReport = report(
    "[$weapon]\ncost = u32\nkind = { enum = [pistol, rifle] }\nweight = f32\ndescription = ?string\n",
    "[wpn_base]\n$schema = $weapon\ncost = 100\nkind = pistol\n\n[wpn_child]:wpn_base\ncost = -1\nextra = 1\n",
    "wpn_child",
  )?;
  let schema = report.schema.as_ref().expect("a schema");

  assert_eq!(schema.name, "$weapon");
  assert_eq!(schema.state, LtxSchemaBindingState::Declared);
  assert_eq!(
    schema.origin,
    Some(LtxResolvedFieldOrigin::Inherited {
      file: Some(String::from("system.ltx")),
      section: String::from("wpn_base"),
    })
  );
  assert!(report.issues.is_empty());
  // The schema's fields in its order, then what the section holds beside them; `$schema` is no row.
  assert_eq!(
    describe_fields(&report),
    [
      "cost: u32 = -1 ('-1' is no whole number from 0 to 4294967295)",
      "kind: pistol, rifle = pistol ()",
      "weight: f32 = - (is missing)",
      "description: ?string = - ()",
      "extra: none = 1 (is not in the schema)",
    ]
  );

  Ok(())
}

#[test]
fn a_report_carries_what_the_schema_says_for_a_person() -> XrfResult {
  let report: LtxSectionSchemaReport = report(
    concat!(
      "[$status]\n@value = { enum = [permanent, none, attachable] }\n",
      "[$weapon]\n@description = \"A weapon in hands.\"\n",
      "scope = { type = $status, default = none }\n",
      "scope.description = \"How the scope is mounted.\"\n",
      "scope.enum_descriptions.none = \"Takes no scope.\"\n",
      "scope.enum_descriptions.permanent = \"Part of the weapon.\"\n",
      "chance = { type = f32, minimum = 0, maximum = 1 }\n",
    ),
    "[wpn]\n$schema = $weapon\nchance = 0.5\n",
    "wpn",
  )?;
  let declared: Vec<&LtxSchemaFieldDeclaration> = report
    .fields
    .iter()
    .filter_map(|field| field.declared.as_ref())
    .collect();

  assert_eq!(
    report.schema.map(|schema| schema.description).as_deref(),
    Some("A weapon in hands.")
  );
  // The name of a shared value would say nothing of the words it takes.
  assert_eq!(declared[0].data_type, "permanent, none, attachable");
  assert_eq!(declared[0].description, "How the scope is mounted.");
  assert_eq!(declared[0].default.as_deref(), Some("none"));
  assert_eq!(
    declared[0]
      .enum_descriptions
      .iter()
      .map(|described| (described.word.as_str(), described.description.as_str()))
      .collect::<Vec<(&str, &str)>>(),
    [("permanent", "Part of the weapon."), ("none", "Takes no scope.")]
  );
  assert_eq!(declared[1].data_type, "f32 from 0 to 1");
  assert!(declared[1].description.is_empty() && declared[1].default.is_none());

  Ok(())
}

#[test]
fn a_section_named_with_an_at_sign_takes_the_schema_of_its_name() -> XrfResult {
  let report: LtxSectionSchemaReport = report(
    "[$wounded]\nhp = { type = f32, minimum = 0 }\n* = any\n",
    "[wounded@guard]\nhp = 1\nsound = help\n",
    "wounded@guard",
  )?;
  let schema = report.schema.as_ref().expect("a schema");

  assert_eq!(schema.name, "$wounded");
  assert_eq!(schema.origin, None);
  assert_eq!(
    describe_fields(&report),
    ["hp: f32 from 0 = 1 ()", "sound: ?any* = help ()"]
  );

  Ok(())
}

#[test]
fn a_word_brings_the_fields_of_the_schema_it_joins() -> XrfResult {
  let report: LtxSectionSchemaReport = report(
    "[$shot]\nkind = { enum = [ray, cone] }\nkind.mapping.cone = $cone\n[$cone]\nangle = f32\n",
    "[a]\n$schema = $shot\nkind = cone\nangle = 5\n",
    "a",
  )?;

  assert!(matches!(
    report.schema.as_ref().and_then(|schema| schema.origin.as_ref()),
    Some(LtxResolvedFieldOrigin::Declared { .. })
  ));
  assert_eq!(
    describe_fields(&report),
    ["kind: ray, cone = cone ()", "angle: f32 = 5 ()"]
  );

  Ok(())
}

#[test]
fn a_section_without_a_schema_answers_its_plain_fields_and_an_undeclared_one_is_an_issue() -> XrfResult {
  const DECLARED: &str = "[$weapon]\ncost = u32\n";
  const CONFIG: &str = "[plain]\ncost = 100\n[wpn]\n$schema = $weapom\ncost = 1\n";

  let plain: LtxSectionSchemaReport = report(DECLARED, CONFIG, "plain")?;
  let undeclared: LtxSectionSchemaReport = report(DECLARED, CONFIG, "wpn")?;

  assert!(plain.schema.is_none() && plain.issues.is_empty());
  assert_eq!(describe_fields(&plain), ["cost: none = 100 ()"]);
  assert_eq!(
    undeclared.schema.map(|schema| schema.state),
    Some(LtxSchemaBindingState::Undeclared)
  );
  assert_eq!(
    undeclared.issues,
    ["names the schema '$weapom', which no file declares; did you mean '$weapon'?"]
  );

  Ok(())
}

#[test]
fn a_schema_that_a_file_which_does_not_read_may_declare_is_unknown_and_no_issue() -> XrfResult {
  let reading: LtxSchemaReading = read_schemas("[$weapon\ncost = u32\n");
  let report: LtxSectionSchemaReport = report_against(&reading, "[wpn]\n$schema = $weapon\ncost = 1\n", "wpn")?;

  assert!(!reading.schemas.is_complete());
  assert_eq!(
    report.schema.map(|schema| schema.state),
    Some(LtxSchemaBindingState::Unknown)
  );
  assert!(report.issues.is_empty());

  Ok(())
}

#[test]
fn a_section_the_root_does_not_hold_is_answered_with_nothing() -> XrfResult {
  let source: LtxMapSource = LtxMapSource::new(&[("system.ltx", "[wpn]\ncost = 1\n")]);
  let resolution: LtxResolution = source.resolve("system.ltx")?;

  assert!(
    LtxRootReader::new("system.ltx", "ltx", &resolution, &source)
      .read_section_schema("missing")
      .is_none()
  );

  Ok(())
}
