use std::path::PathBuf;

use xrf_error::{XrfError, XrfResult};
use xrf_fs::HostLinkPolicy;
use xrf_testing::{GeneratedResources, HostFilesystem};

use crate::language::translation_language::TranslationLanguage;
use crate::project::parse::translation_parse_options::TranslationParseOptions;
use crate::project::parse::translation_parse_result::TranslationParseResult;
use crate::project::parse::translation_parser::TranslationParser;
use crate::project::tests::fixtures::{roots, table};

fn options(root: &str, language: TranslationLanguage, output_directory: PathBuf) -> TranslationParseOptions {
  TranslationParseOptions {
    job: Default::default(),
    listener: None,
    roots: roots(root),
    prefix: None,
    language,
    output_directory,
    file: None,
    is_overwrite: false,
    is_dry_run: false,
    link_policy: Default::default(),
  }
}

fn output(test_root: &str) -> XrfResult<PathBuf> {
  let path: PathBuf = GeneratedResources::path(&format!("{test_root}/output"));

  if path.exists() {
    xrf_fs::remove_dir_all(&path)?;
  }

  Ok(path)
}

fn read(path: &PathBuf) -> String {
  xrf_fs::read_to_string(path).expect("Expected the written source")
}

/// Writes the table in its language's code page. A table has no byte order mark, so Russian written as UTF-8 would be
/// read as Windows-1251.
fn write_table(relative_path: &str, language: TranslationLanguage, id: &str, text: &str) -> XrfResult {
  let source: String = format!(
    "<?xml version=\"1.0\" encoding=\"{}\" ?>
{}",
    language.get_encoding_label(),
    table(id, text)
  );

  GeneratedResources::write(relative_path, language.get_encoding().encode(&source)?)?;

  Ok(())
}

#[test]
fn imports_one_language_into_a_new_source() -> XrfResult {
  let root: &str = "parse_run/first_import";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_medkit", "Medkit"))?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert_eq!(result.stats.files_read, 1);
  assert_eq!(result.stats.files_created, 1);
  assert_eq!(result.stats.entries_inserted, 1);
  assert_eq!(result.language, "eng");
  assert!(!result.is_dry_run);

  let written: String = read(&output_directory.join("st_items.json"));

  assert!(written.contains("\"st_medkit\""));
  assert!(written.contains("\"eng\": \"Medkit\""));
  assert!(written.ends_with('\n'));

  Ok(())
}

#[test]
fn a_second_language_merges_into_the_same_file() -> XrfResult {
  let root: &str = "parse_run/second_language";
  let output_directory: PathBuf = output(root)?;

  write_table(
    &format!("{root}/eng/st_items.xml"),
    TranslationLanguage::English,
    "st_medkit",
    "Medkit",
  )?;
  write_table(
    &format!("{root}/rus/st_items.xml"),
    TranslationLanguage::Russian,
    "st_bread",
    "Хлеб",
  )?;

  TranslationParser::parse(&options(
    &format!("{root}/eng"),
    TranslationLanguage::English,
    output_directory.clone(),
  ))?;

  let second: TranslationParseResult = TranslationParser::parse(&options(
    &format!("{root}/rus"),
    TranslationLanguage::Russian,
    output_directory.clone(),
  ))?;

  assert_eq!(second.stats.files_updated, 1);
  assert_eq!(second.stats.entries_inserted, 1);
  // `st_medkit` has no Russian and `st_bread` no English.
  assert_eq!(second.stats.placeholders_added, 2);

  let merged: serde_json::Value = serde_json::from_str(&read(&output_directory.join("st_items.json"))).unwrap();

  assert_eq!(merged["st_medkit"]["eng"], "Medkit");
  assert!(merged["st_medkit"]["rus"].is_null());
  assert_eq!(merged["st_bread"]["rus"], "Хлеб");
  assert!(merged["st_bread"]["eng"].is_null());

  Ok(())
}

#[test]
fn running_the_same_import_twice_writes_nothing_the_second_time() -> XrfResult {
  let root: &str = "parse_run/idempotent";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_medkit", "Medkit"))?;

  TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  let again: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory))?;

  assert_eq!(again.stats.files_unchanged, 1);
  assert_eq!(again.stats.files_updated, 0);
  assert_eq!(again.stats.entries_unchanged, 1);

  Ok(())
}

#[test]
fn existing_text_survives_unless_overwrite_is_asked_for() -> XrfResult {
  let root: &str = "parse_run/conflict";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_medkit", "Medkit"))?;

  xrf_fs::create_dir_all(&output_directory)?;
  xrf_fs::write(
    output_directory.join("st_items.json"),
    r#"{"st_medkit":{"eng":"First aid kit"}}"#,
  )?;

  let kept: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert_eq!(kept.stats.entries_conflicted, 1);
  assert!(read(&output_directory.join("st_items.json")).contains("First aid kit"));

  let mut overwriting = options(root, TranslationLanguage::English, output_directory.clone());

  overwriting.is_overwrite = true;

  let replaced: TranslationParseResult = TranslationParser::parse(&overwriting)?;

  assert_eq!(replaced.stats.entries_conflicted, 1);
  assert!(read(&output_directory.join("st_items.json")).contains("Medkit"));

  Ok(())
}

#[test]
fn a_dry_run_reports_what_it_would_have_written_and_writes_nothing() -> XrfResult {
  let root: &str = "parse_run/dry";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_medkit", "Medkit"))?;

  let mut dry = options(root, TranslationLanguage::English, output_directory.clone());

  dry.is_dry_run = true;

  let result: TranslationParseResult = TranslationParser::parse(&dry)?;

  assert!(result.is_dry_run);
  assert_eq!(result.stats.files_created, 1);
  assert_eq!(result.stats.entries_inserted, 1);
  assert!(!output_directory.join("st_items.json").exists());
  assert!(!output_directory.exists(), "a dry run created the output directory");

  Ok(())
}

#[test]
fn nested_sources_keep_their_directories_apart() -> XrfResult {
  // Tables of one name in different directories stay separate files.
  let root: &str = "parse_run/nested";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/one/common.xml"), table("st_one", "One"))?;
  GeneratedResources::write(&format!("{root}/eng/two/common.xml"), table("st_two", "Two"))?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert!(output_directory.join("one/common.json").is_file());
  assert!(output_directory.join("two/common.json").is_file());
  // The game never loads a table below the language directory.
  assert_eq!(
    result
      .get_findings()
      .iter()
      .filter(|finding| finding.rule_id().as_str() == "translations.nested")
      .count(),
    2
  );

  Ok(())
}

#[test]
fn a_single_table_can_be_selected_by_name() -> XrfResult {
  let root: &str = "parse_run/selected";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_medkit", "Medkit"))?;
  GeneratedResources::write(&format!("{root}/eng/st_ui.xml"), table("st_start", "Start"))?;

  let mut selected = options(root, TranslationLanguage::English, output_directory.clone());

  selected.file = Some(String::from("st_items.xml"));

  let result: TranslationParseResult = TranslationParser::parse(&selected)?;

  assert_eq!(result.stats.files_read, 1);
  assert!(output_directory.join("st_items.json").is_file());
  assert!(!output_directory.join("st_ui.json").exists());

  Ok(())
}

#[test]
fn an_unreadable_table_costs_its_own_strings_and_not_the_import() -> XrfResult {
  let root: &str = "parse_run/damaged";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_good.xml"), table("st_medkit", "Medkit"))?;
  GeneratedResources::write(&format!("{root}/eng/st_bad.xml"), "<string_table><string id=")?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert_eq!(result.stats.files_read, 1);
  assert_eq!(result.stats.files_skipped, 1);
  assert!(output_directory.join("st_good.json").is_file());
  assert!(
    result
      .get_findings()
      .iter()
      .any(|finding| finding.rule_id().as_str() == "translations.unreadable")
  );

  Ok(())
}

#[test]
fn an_unreadable_source_is_left_alone_and_the_next_table_is_imported() -> XrfResult {
  let root: &str = "parse_run/unmergeable";
  let output_directory: PathBuf = output(root)?;
  let broken: PathBuf = output_directory.join("st_a_broken.json");

  GeneratedResources::write(&format!("{root}/eng/st_a_broken.xml"), table("st_medkit", "Medkit"))?;
  GeneratedResources::write(&format!("{root}/eng/st_b_good.xml"), table("st_bread", "Bread"))?;
  xrf_fs::create_dir_all(&output_directory)?;
  xrf_fs::write(&broken, "{ \"st_medkit\": ")?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert_eq!(result.stats.files_read, 1);
  assert_eq!(result.stats.files_skipped, 1);
  assert_eq!(read(&broken), "{ \"st_medkit\": ");
  assert!(output_directory.join("st_b_good.json").is_file());
  assert!(
    result
      .get_findings()
      .iter()
      .any(|finding| finding.rule_id().as_str() == "translations.unmergeable")
  );

  Ok(())
}

#[test]
fn xml_that_is_not_a_string_table_is_skipped_rather_than_written_empty() -> XrfResult {
  // The vanilla engine keeps the marker file `openxray.xml` in language directories; it is not a table.
  let root: &str = "parse_run/not_a_table";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/openxray.xml"), "<openxray></openxray>")?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  assert_eq!(result.stats.files_read, 0);
  assert_eq!(result.stats.files_skipped, 1);
  assert!(!output_directory.join("openxray.json").exists());

  Ok(())
}

#[test]
fn a_repeated_id_keeps_the_last_and_says_so() -> XrfResult {
  let root: &str = "parse_run/duplicate";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(
    &format!("{root}/eng/st_items.xml"),
    "<string_table>\
       <string id=\"st_a\"><text>first</text></string>\
       <string id=\"st_a\"><text>second</text></string>\
     </string_table>",
  )?;

  let result: TranslationParseResult =
    TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  // `CStringTable::Load` keeps the last one.
  assert!(read(&output_directory.join("st_items.json")).contains("second"));
  assert!(
    result
      .get_findings()
      .iter()
      .any(|finding| finding.rule_id().as_str() == "translations.duplicate")
  );

  Ok(())
}

#[test]
fn multi_line_text_is_imported_as_an_array() -> XrfResult {
  let root: &str = "parse_run/multiline";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_a", "first\\nsecond"))?;

  TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory.clone()))?;

  let written: serde_json::Value = serde_json::from_str(&read(&output_directory.join("st_items.json"))).unwrap();

  assert_eq!(written["st_a"]["eng"][0], "first");
  assert_eq!(written["st_a"]["eng"][1], "second");

  Ok(())
}

#[test]
fn a_scope_holding_no_string_tables_is_refused() -> XrfResult {
  // A mistyped prefix must not look like a clean import.
  let root: &str = "parse_run/empty";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/notes.txt"), "not a translation")?;

  let error = TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory)).unwrap_err();

  assert!(error.to_string().contains("No string tables to import"));

  Ok(())
}

#[test]
fn a_file_selector_that_names_nothing_is_refused() -> XrfResult {
  let root: &str = "parse_run/absent_file";
  let output_directory: PathBuf = output(root)?;

  GeneratedResources::write(&format!("{root}/eng/st_items.xml"), table("st_a", "A"))?;

  let mut selected = options(root, TranslationLanguage::English, output_directory);

  selected.file = Some(String::from("st_absent.xml"));

  let error = TranslationParser::parse(&selected).unwrap_err();

  assert!(error.to_string().contains("st_absent.xml"));

  Ok(())
}

/// Links the output's `ui` directory to a sentinel, or returns `None` when this host cannot create the link.
fn linked_output(root: &str) -> XrfResult<Option<(PathBuf, PathBuf)>> {
  GeneratedResources::write(&format!("{root}/eng/ui/st_ui.xml"), table("st_ui", "UI"))?;

  let destination: PathBuf = GeneratedResources::create_dir(&format!("{root}-destination"))?;

  let sentinel: PathBuf = destination.join("sentinel");
  let output_directory: PathBuf = destination.join("output");

  xrf_fs::create_dir_all(&sentinel)?;
  xrf_fs::create_dir_all(&output_directory)?;

  if !HostFilesystem::link_directory(&sentinel, &output_directory.join("ui")) {
    return Ok(None);
  }

  Ok(Some((output_directory, sentinel)))
}

#[test]
fn follows_a_directory_link_below_the_output_by_default() -> XrfResult {
  let root: &str = "parse_run/link_follow";

  let Some((output_directory, sentinel)) = linked_output(root)? else {
    return Ok(());
  };

  TranslationParser::parse(&options(root, TranslationLanguage::English, output_directory))?;

  assert!(read(&sentinel.join("st_ui.json")).contains("\"eng\": \"UI\""));

  Ok(())
}

#[test]
fn refuses_a_directory_link_below_the_output_when_asked() -> XrfResult {
  let root: &str = "parse_run/link_refuse";

  let Some((output_directory, sentinel)) = linked_output(root)? else {
    return Ok(());
  };

  let mut refusing = options(root, TranslationLanguage::English, output_directory);

  refusing.link_policy = HostLinkPolicy::Refuse;

  assert!(matches!(
    TranslationParser::parse(&refusing),
    Err(XrfError::Invalid { .. })
  ));
  assert!(
    !sentinel.join("st_ui.json").exists(),
    "a source was written through a refused link"
  );

  Ok(())
}
