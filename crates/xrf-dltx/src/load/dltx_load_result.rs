use xrf_collections::{BTreeMap, BTreeSet};

use crate::load::dltx_item::DltxItem;
use crate::resolve::dltx_diagnostic::DltxDiagnostic;

/// Statements recorded by one load pass, before any of them is resolved.
#[derive(Debug, Default)]
pub(crate) struct DltxLoadResult {
  /// Plain sections, by lowercased name.
  pub(crate) base: BTreeMap<String, Vec<DltxItem>>,
  /// Contents of `![section]` and `@[section]`, by lowercased name.
  pub(crate) overrides: BTreeMap<String, Vec<DltxItem>>,
  /// `>key` and `<key` operations, by lowercased section name, in the order read.
  pub(crate) list_operations: BTreeMap<String, Vec<DltxItem>>,
  /// Targets of `!![section]`, deleted after everything else resolves.
  pub(crate) deleted_sections: BTreeSet<String>,
  /// Parent tokens of plain headers; a leading `!` removes the parent.
  pub(crate) base_parents: BTreeMap<String, Vec<String>>,
  /// Parent tokens of override headers.
  pub(crate) override_parents: BTreeMap<String, Vec<String>>,
  /// Names of `@[section]` headers, which get an empty base section when nothing else declares one.
  pub(crate) safe_created: BTreeSet<String>,
  /// Path of the config that declared each plain section, for the duplicate error and the origin of the resolved
  /// section.
  pub(crate) section_files: BTreeMap<String, String>,
  /// Diagnostics of the load pass.
  pub(crate) diagnostics: Vec<DltxDiagnostic>,
}

impl DltxLoadResult {
  /// Creates an empty base section for every `@[section]` that nothing declared.
  ///
  /// A plain `![section]` is dropped instead.
  pub(crate) fn create_safe_sections(&mut self) {
    for section in &self.safe_created {
      self.base.entry(section.clone()).or_default();
    }
  }
}
