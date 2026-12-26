use serde::Serialize;
use xrf_ltx::fold_section_name;

/// Declaration search by section, field, value, or any combination; an empty query matches nothing.
///
/// Names match whole, and a value matches as a case-sensitive substring of the text after `=`. A query naming only a
/// section matches headers; any other query matches field lines.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LtxDeclarationQuery {
  /// Section name without its brackets or operation prefix.
  pub section: Option<String>,
  /// Case-sensitive field name without its operation prefix.
  pub field: Option<String>,
  /// Text the written value must contain.
  pub value: Option<String>,
  /// Whether section names ignore case, as `LtxDialect::is_folding_section_names` says; true for both shipped dialects.
  pub is_section_case_folded: bool,
}

impl LtxDeclarationQuery {
  /// Returns whether a section header matches this query.
  pub fn matches_header(&self, section: &str) -> bool {
    self.field.is_none() && self.value.is_none() && self.matches_section_name(section)
  }

  /// Returns whether a field line matches this query.
  ///
  /// `section` is the header above the line; a key before the first header never matches a query naming a section. A
  /// key without a value never matches a value query.
  pub fn matches_field(&self, section: Option<&str>, field: &str, value: Option<&str>) -> bool {
    if self.field.is_none() && self.value.is_none() {
      return false;
    }

    if self.section.is_some() && !section.is_some_and(|section| self.matches_section_name(section)) {
      return false;
    }

    if self.field.as_deref().is_some_and(|wanted| wanted != field) {
      return false;
    }

    match self.value.as_deref() {
      Some(wanted) => value.is_some_and(|written| written.contains(wanted)),
      None => true,
    }
  }

  /// Returns whether `name` is the section this query names, ignoring case when the query folds it.
  pub fn matches_section_name(&self, name: &str) -> bool {
    match self.section.as_deref() {
      Some(wanted) if self.is_section_case_folded => fold_section_name(wanted) == fold_section_name(name),
      Some(wanted) => wanted == name,
      None => false,
    }
  }
}
