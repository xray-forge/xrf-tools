//! Files that hold one definition with no header.

use xrf_ltx_schema::{LtxSchemaReader, LtxSchemaReading};

use crate::check::headerless_definition_reader::HeaderlessDefinitionReader;
use crate::issue::definition_issues::DefinitionIssues;
use crate::names::definition_names::DefinitionNames;
use crate::source::definition_source::DefinitionSource;
use crate::tests::fixtures::load;
use crate::tree::definition_entry::DefinitionEntry;

const SCHEMAS: &str = "\
[$weapon]
@kind = weapon

[$note]
weapon = { reference = $weapon, optional = true }
volume = f32
fade = ?$note.fade

[$note.fade]
time = f32
";

/// Reads `text`, which may name the weapon `wpn_ak74`, by the schema `$note`. Returns its issues as lines.
fn read(text: &str) -> (Option<DefinitionEntry>, Vec<String>) {
  let mut reader: LtxSchemaReader = LtxSchemaReader::default();

  reader.add_text("a.schema.ltx", SCHEMAS);

  let LtxSchemaReading { schemas, issues } = reader.read();

  assert!(issues.is_empty(), "{issues:?}");

  let names: DefinitionNames = load("[weapon.wpn_ak74]\n").tree.collect_names();
  let source: DefinitionSource = DefinitionSource {
    path: String::from("note.ltx"),
    bytes: text.as_bytes().to_vec(),
  };
  let mut issues: DefinitionIssues = DefinitionIssues::default();
  let entry: Option<DefinitionEntry> = HeaderlessDefinitionReader {
    schemas: &schemas,
    schema: schemas.get("note").expect("a schema"),
    names: &names,
  }
  .read(&source, &mut issues);

  (entry, issues.iter().map(ToString::to_string).collect())
}

#[test]
fn a_file_without_a_header_holds_one_definition() {
  let (entry, issues) = read("; Loud.\nweapon = wpn_ak74\nvolume = 0.5\nfade = { time = 2 }\n");
  let entry: DefinitionEntry = entry.expect("a definition");

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(
    entry
      .list_fields()
      .map(|(path, field)| format!("{path} = {} at {}", field.value, field.location))
      .collect::<Vec<_>>(),
    [
      "fade.time = 2 at note.ltx:4",
      "volume = 0.5 at note.ltx:3",
      "weapon = wpn_ak74 at note.ltx:2",
    ]
  );
}

#[test]
fn a_problem_names_the_field_and_no_definition() {
  let tell = |text: &str| {
    let (entry, issues) = read(text);

    assert!(entry.is_none(), "{text}");

    issues
  };

  assert_eq!(tell(""), ["note.ltx:1: failure: volume: is missing"]);
  assert_eq!(
    tell("volume = loud\nweapon = wpn_ak47\nvolume = 1\n"),
    [
      "note.ltx:3: failure: volume: is written already at note.ltx:1",
      "note.ltx:1: failure: volume: 'loud' is no number",
      "note.ltx:2: failure: weapon: nothing declares [weapon.wpn_ak47]; did you mean 'wpn_ak74'?",
    ]
  );
  assert_eq!(
    tell("[note.a]\nvolume = 1\n"),
    [
      "note.ltx:1: failure: [note.a]: this file takes no header: it holds the fields of one definition, which its path \
       names"
    ]
  );
  assert_eq!(
    tell("!volume\n"),
    ["note.ltx:1: failure: volume: '!' changes a field, and a file with no header has nothing to change"]
  );
}

#[test]
fn a_field_that_nothing_reads_is_only_a_warning() {
  let (entry, issues) = read("volume = 1\nvolme = 1\n");

  assert!(entry.is_some());
  assert_eq!(
    issues,
    ["note.ltx:2: warning: volme: nothing reads it; did you mean 'volume'?"]
  );
}
