use std::sync::Arc;

use xrf_collections::BTreeMap;

use crate::resolve::dltx_diagnostic::DltxDiagnostic;
use crate::resolve::dltx_provenance::DltxProvenance;

/// Resolved config tree, with the origins of its fields.
#[derive(Debug, Default)]
pub(crate) struct DltxResolveResult {
  /// Sections by lowercased name, each field by key, in the engine's order.
  pub sections: BTreeMap<Arc<str>, BTreeMap<Arc<str>, Arc<str>>>,
  pub provenance: DltxProvenance,
  pub diagnostics: Vec<DltxDiagnostic>,
}

impl DltxResolveResult {
  /// Returns the resolved value of one field.
  #[cfg(test)]
  pub(crate) fn get(&self, section: &str, key: &str) -> Option<&str> {
    self
      .sections
      .get(section)
      .and_then(|fields| fields.get(key))
      .map(|value| &**value)
  }

  /// Returns the section names, sorted.
  #[cfg(test)]
  pub(crate) fn list_sections(&self) -> Vec<&str> {
    self.sections.keys().map(|section| &**section).collect()
  }
}
