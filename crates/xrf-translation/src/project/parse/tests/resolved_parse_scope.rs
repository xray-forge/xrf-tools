use xrf_error::XrfResult;
use xrf_testing::GeneratedResources;

use crate::language::translation_language::TranslationLanguage;
use crate::project::parse::resolved_parse_scope::ResolvedParseScope;
use crate::project::tests::fixtures::{roots, table};

#[test]
fn an_installation_root_resolves_down_to_the_language_directory() -> XrfResult {
  let root: &str = "parse_scope/from_root";

  GeneratedResources::write(&format!("{root}/configs/text/eng/st_a.xml"), table("st_a", "A"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    None,
    TranslationLanguage::English,
  )?;

  assert_eq!(scope.prefix(), r"configs\text\eng");

  Ok(())
}

#[test]
fn a_text_root_resolves_down_to_the_language_directory() -> XrfResult {
  let root: &str = "parse_scope/from_text";

  GeneratedResources::write(&format!("{root}/eng/st_a.xml"), table("st_a", "A"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    None,
    TranslationLanguage::English,
  )?;

  assert_eq!(scope.prefix(), "eng");

  Ok(())
}

#[test]
fn a_language_directory_named_directly_is_taken_as_it_is() -> XrfResult {
  let root: &str = "parse_scope/leaf";

  GeneratedResources::write(&format!("{root}/st_a.xml"), table("st_a", "A"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    None,
    TranslationLanguage::English,
  )?;

  assert_eq!(scope.prefix(), "");
  assert_eq!(scope.describe(), "<root>");

  Ok(())
}

#[test]
fn an_explicit_prefix_is_obeyed_without_searching() -> XrfResult {
  let root: &str = "parse_scope/explicit";

  GeneratedResources::write(&format!("{root}/configs/text/rus/st_a.xml"), table("st_a", "А"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    Some(r"configs\text\rus"),
    TranslationLanguage::Russian,
  )?;

  assert_eq!(scope.prefix(), r"configs\text\rus");

  Ok(())
}

#[test]
fn a_text_root_holding_several_languages_still_resolves_to_the_one_named() -> XrfResult {
  // The language directory is entered before the check for other languages.
  let root: &str = "parse_scope/several";

  GeneratedResources::write(&format!("{root}/eng/st_a.xml"), table("st_a", "A"))?;
  GeneratedResources::write(&format!("{root}/rus/st_a.xml"), table("st_a", "A"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    None,
    TranslationLanguage::English,
  )?;

  assert_eq!(scope.prefix(), "eng");

  Ok(())
}

#[test]
fn a_scope_still_holding_another_language_is_refused() -> XrfResult {
  // Tables sit directly in the scope, so a recursive listing would also import the Russian directory as English.
  let root: &str = "parse_scope/mixed";

  GeneratedResources::write(&format!("{root}/st_a.xml"), table("st_a", "A"))?;
  GeneratedResources::write(&format!("{root}/rus/st_b.xml"), table("st_b", "B"))?;

  let error = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    Some(""),
    TranslationLanguage::English,
  )
  .unwrap_err();

  assert!(error.to_string().contains("hold other languages"));
  assert!(error.to_string().contains("rus"));

  Ok(())
}

#[test]
fn map_desc_is_not_mistaken_for_another_language() -> XrfResult {
  // The engine does not count `map_desc` as a language.
  let root: &str = "parse_scope/map_desc";

  GeneratedResources::write(&format!("{root}/st_a.xml"), table("st_a", "A"))?;
  GeneratedResources::write(&format!("{root}/map_desc/st_b.xml"), table("st_b", "B"))?;

  let scope = ResolvedParseScope::resolve(
    &roots(root).to_search_plan()?.open()?,
    Some(""),
    TranslationLanguage::English,
  )?;

  assert_eq!(scope.prefix(), "");

  Ok(())
}
