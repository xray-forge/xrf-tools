use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::project::describe::translation_project_mode::TranslationProjectMode;
use crate::project::tests::fixtures::roots;

#[test]
fn language_directories_under_the_text_prefix_look_like_gamedata() -> XrfResult {
  let root: &str = "layout/gamedata";

  GeneratedResources::write(
    &format!("{root}/configs/text/rus/st_test.xml"),
    "<string_table></string_table>",
  )?;

  assert_eq!(
    TranslationProjectMode::detect(&roots(root))?,
    TranslationProjectMode::Gamedata
  );

  Ok(())
}

#[test]
fn a_json_map_looks_like_a_source_tree() -> XrfResult {
  let root: &str = "layout/source_json";

  GeneratedResources::write(
    &format!("{root}/translations/st_test.json"),
    r#"{"st_hello":{"eng":"Hello"}}"#,
  )?;

  assert_eq!(
    TranslationProjectMode::detect(&roots(root))?,
    TranslationProjectMode::Source
  );

  Ok(())
}

#[test]
fn xml_under_the_source_prefix_is_not_evidence_of_a_source_tree() -> XrfResult {
  // XML is built from sources and is no evidence of a source tree.
  let root: &str = "layout/built_xml";

  GeneratedResources::write(
    &format!("{root}/translations/dialogs.eng.xml"),
    "<string_table></string_table>",
  )?;
  GeneratedResources::write(
    &format!("{root}/configs/text/rus/st_test.xml"),
    "<string_table></string_table>",
  )?;

  assert_eq!(
    TranslationProjectMode::detect(&roots(root))?,
    TranslationProjectMode::Gamedata
  );

  Ok(())
}

#[test]
fn a_tree_holding_both_reads_as_a_source_tree() -> XrfResult {
  // Only a source tree has JSON sources, so they outrank a language directory.
  let root: &str = "layout/both";

  GeneratedResources::write(
    &format!("{root}/translations/st_test.json"),
    r#"{"st_hello":{"eng":"Hello"}}"#,
  )?;
  GeneratedResources::write(
    &format!("{root}/configs/text/rus/st_test.xml"),
    "<string_table></string_table>",
  )?;

  assert_eq!(
    TranslationProjectMode::detect(&roots(root))?,
    TranslationProjectMode::Source
  );

  Ok(())
}

#[test]
fn an_unreadable_root_falls_back_to_source() -> XrfResult {
  // A gamedata guess would preselect the mode that rewrites shipped files.
  assert_eq!(
    TranslationProjectMode::detect(&roots("layout/does_not_exist"))?,
    TranslationProjectMode::Source
  );

  Ok(())
}
