use std::path::{Path, PathBuf};

use xrf_collections::{HashMap, OrderedMap};
use xrf_error::{XrfError, XrfResult};
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayLogicalPath, XrayLookupScope, XraySearch, XrayVfs};

use crate::json::translation_json_reader::TranslationJsonReader;
use crate::project::describe::translation_file::TranslationFile;
use crate::project::describe::translation_project_descriptor::TranslationProjectDescriptor;
use crate::project::describe::translation_source::TranslationSource;
use crate::project::translation_editor::TranslationEditor;
use crate::text::translation_edit::TranslationEdit;
use crate::text::translation_variant::TranslationVariant;
use crate::xml::translation_table_entry::TranslationTableEntry;
use crate::xml::translation_xml_reader::TranslationXmlReader;

fn set(id: &str, text: &str) -> TranslationEdit {
  TranslationEdit::Set {
    id: String::from(id),
    value: TranslationVariant::String(String::from(text)),
  }
}

#[test]
fn routes_a_json_source_to_the_json_writer() -> XrfResult {
  let path = GeneratedResources::write("project_edit/dispatch.json", r#"{"st_a":{"eng":"A"}}"#)?;

  TranslationEditor::apply_edits(&path, "eng", &[set("st_a", "B")])?;

  assert_eq!(
    TranslationJsonReader::read(&path)?["st_a"]["eng"],
    Some(TranslationVariant::String(String::from("B")))
  );

  Ok(())
}

#[test]
fn routes_an_xml_source_to_the_splice_writer() -> XrfResult {
  let path = GeneratedResources::write(
    "project_edit/dispatch.xml",
    "<string_table><string id=\"st_a\"><text>A</text></string></string_table>",
  )?;

  TranslationEditor::apply_edits(&path, "eng", &[set("st_a", "B")])?;

  assert_eq!(
    TranslationXmlReader::read(&path)?,
    vec![TranslationTableEntry::new("st_a", "B")]
  );

  Ok(())
}

/// The dispatch compared `Path::extension` against a lower-case spelling, so a source the author named in upper case
/// was reported as a file this cannot write - while every reader in the crate opened it without complaint.
#[test]
fn routes_a_source_whatever_case_its_name_was_typed_in() -> XrfResult {
  let path: PathBuf = GeneratedResources::write("project_edit/AUTHORED_CASE.JSON", r#"{"st_a":{"eng":"A"}}"#)?;

  TranslationEditor::apply_edits(&path, "eng", &[set("st_a", "B")])?;

  assert_eq!(
    TranslationJsonReader::read(&path)?["st_a"]["eng"],
    Some(TranslationVariant::String(String::from("B")))
  );

  let path: PathBuf = GeneratedResources::write(
    "project_edit/AUTHORED_CASE.XML",
    "<string_table><string id=\"st_a\"><text>A</text></string></string_table>",
  )?;

  TranslationEditor::apply_edits(&path, "eng", &[set("st_a", "B")])?;

  assert_eq!(
    TranslationXmlReader::read(&path)?,
    vec![TranslationTableEntry::new("st_a", "B")]
  );

  Ok(())
}

/// And a name that merely ends with the letters is still not a translation, which is the splitter's rule.
#[test]
fn refuses_a_name_that_merely_ends_with_a_supported_extension() {
  let error = TranslationEditor::apply_edits(Path::new("translations/notesxml"), "eng", &[]).unwrap_err();

  assert!(error.to_string().contains("not a file this can write"));
}

#[test]
fn refuses_a_file_it_has_no_writer_for() {
  let error = TranslationEditor::apply_edits(Path::new("translations/notes.txt"), "eng", &[]).unwrap_err();

  assert!(error.to_string().contains("not a file this can write"));
}

#[test]
fn renders_a_json_source_edited_as_apply_edits_writes_it() -> XrfResult {
  let existing: &str = "{\r\n  \"st_a\": {\r\n    \"eng\": \"A\"\r\n  }\r\n}\r\n";
  let path = GeneratedResources::write("project_edit/render.json", existing)?;

  let rendered: Vec<u8> = TranslationEditor::render_edits(
    &XrayLogicalPath::new(r"translations\render.json")?,
    existing.as_bytes(),
    "eng",
    &[set("st_a", "B")],
  )?;

  TranslationEditor::apply_edits(&path, "eng", &[set("st_a", "B")])?;

  assert_eq!(
    rendered,
    xrf_fs::read(&path)?,
    "a commit writes what an in-place save did"
  );
  assert!(
    String::from_utf8_lossy(&rendered).contains("\r\n"),
    "the file's line endings stay"
  );

  Ok(())
}

#[test]
fn renders_a_string_table_edited_leaving_every_untouched_byte() -> XrfResult {
  let existing: &str = concat!(
    "<?xml version=\"1.0\" encoding=\"windows-1251\"?>\n",
    "<string_table>\n",
    "  <string id=\"st_a\">\n    <text>A</text>\n  </string>\n",
    "  <!-- kept -->\n",
    "</string_table>\n"
  );

  let rendered: String = String::from_utf8(TranslationEditor::render_edits(
    &XrayLogicalPath::new(r"configs\text\eng\st_render.xml")?,
    existing.as_bytes(),
    "eng",
    &[set("st_a", "B")],
  )?)
  .expect("the table stays ASCII");

  assert_eq!(rendered, existing.replace("<text>A</text>", "<text>B</text>"));

  Ok(())
}

/// The JSON sources every saved project holds, each in English and Russian.
const SAVED_FILES: [&str; 2] = ["st_save.json", "st_other.json"];

/// A search over one loose tree holding two two-language JSON sources, and the project describing where each
/// language of each is read from.
fn json_project(name: &str) -> XrfResult<(PathBuf, XraySearch, TranslationProjectDescriptor)> {
  let mut root: PathBuf = PathBuf::new();
  let mut files: OrderedMap<String, TranslationFile> = OrderedMap::default();

  for file in SAVED_FILES {
    let path: PathBuf = GeneratedResources::write(
      &format!("project_edit/{name}/translations/{file}"),
      r#"{"st_a":{"eng":"A","rus":"А"}}"#,
    )?;
    let source: TranslationSource = TranslationSource::new(format!(r"translations\{file}"), None);

    root = path
      .parent()
      .and_then(Path::parent)
      .expect("the fixture sits two directories down")
      .to_path_buf();
    files.insert(
      String::from(file),
      TranslationFile {
        sources: [(String::from("eng"), source.clone()), (String::from("rus"), source)]
          .into_iter()
          .collect(),
        ..TranslationFile::default()
      },
    );
  }

  let mut vfs: XrayVfs = XrayVfs::new();

  vfs.mount_directory("", &root)?;

  Ok((
    root.join("translations"),
    XraySearch::new(vfs).with_search_path("project", XrayLookupScope::all()),
    TranslationProjectDescriptor {
      files,
      ..TranslationProjectDescriptor::default()
    },
  ))
}

fn read_saved(directory: &Path, file: &str, language: &str) -> XrfResult<Option<TranslationVariant>> {
  Ok(TranslationJsonReader::read(&directory.join(file))?["st_a"][language].clone())
}

fn text(value: &str) -> Option<TranslationVariant> {
  Some(TranslationVariant::String(String::from(value)))
}

#[test]
fn saves_every_language_of_every_file_in_one_transaction() -> XrfResult {
  let (directory, search, project) = json_project("save_languages")?;
  let languages: HashMap<String, Vec<TranslationEdit>> = HashMap::from([
    (String::from("eng"), vec![set("st_a", "B")]),
    (String::from("rus"), vec![set("st_a", "Б")]),
  ]);
  let edits: HashMap<String, HashMap<String, Vec<TranslationEdit>>> = SAVED_FILES
    .map(|file| (String::from(file), languages.clone()))
    .into_iter()
    .collect();

  let transaction = TranslationEditor::build_save_transaction(&search, &project, &edits)?;

  // Nothing is written until the transaction commits.
  assert_eq!(read_saved(&directory, SAVED_FILES[0], "eng")?, text("A"));

  search.get_vfs().commit(&transaction)?;

  for file in SAVED_FILES {
    assert_eq!(read_saved(&directory, file, "eng")?, text("B"));
    assert_eq!(
      read_saved(&directory, file, "rus")?,
      text("Б"),
      "the second language applies over the first rather than replacing it"
    );
  }

  Ok(())
}

#[test]
fn refuses_to_save_a_language_with_no_copy_or_a_file_the_project_lacks() -> XrfResult {
  let (_, search, project) = json_project("save_missing")?;
  let save = |file: &str, language: &str| {
    TranslationEditor::build_save_transaction(
      &search,
      &project,
      &HashMap::from([(
        String::from(file),
        HashMap::from([(String::from(language), vec![set("st_a", "Б")])]),
      )]),
    )
    .map(|_| ())
  };

  let missing_language: XrfError = save(SAVED_FILES[0], "ukr").unwrap_err();
  let missing_file: XrfError = save("st_missing.json", "eng").unwrap_err();

  assert!(
    missing_language.to_string().contains("nothing on disk for 'ukr'"),
    "{missing_language}"
  );
  assert!(
    missing_file
      .to_string()
      .contains("'st_missing.json' is not part of the project"),
    "{missing_file}"
  );

  Ok(())
}

#[test]
fn refuses_to_render_a_file_it_cannot_write() -> XrfResult {
  let error =
    TranslationEditor::render_edits(&XrayLogicalPath::new(r"configs\system.ltx")?, b"", "eng", &[]).unwrap_err();

  assert!(error.to_string().contains(r"configs\system.ltx"), "{error}");

  Ok(())
}
