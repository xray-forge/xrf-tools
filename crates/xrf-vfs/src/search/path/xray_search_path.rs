use xrf_error::XrfResult;

use crate::mount::XraySkippedMount;
use crate::search::XrayLookupScope;

/// One place a search looks, and the name a report calls it by: what Source's file system calls a path ID, a named
/// group of mounts searched together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XraySearchPath {
  label: String,
  scope: XrayLookupScope,
  skipped: Vec<XraySkippedMount>,
}

impl XraySearchPath {
  pub fn new(label: impl Into<String>, scope: XrayLookupScope) -> Self {
    Self::planned(label, scope, Vec::new())
  }

  /// A search path as [`crate::XraySearchPlan::mount_into`] produced it, carrying what its own plan could not open.
  pub(crate) fn planned(label: impl Into<String>, scope: XrayLookupScope, skipped: Vec<XraySkippedMount>) -> Self {
    Self {
      label: label.into(),
      scope,
      skipped,
    }
  }

  /// This search path searching the logical subtree `prefix` alone, its own prefix replaced.
  pub(crate) fn with_prefix(self, prefix: &str) -> XrfResult<Self> {
    Ok(Self {
      scope: self.scope.with_prefix(prefix)?,
      ..self
    })
  }

  pub fn get_label(&self) -> &str {
    &self.label
  }

  pub fn get_scope(&self) -> &XrayLookupScope {
    &self.scope
  }

  /// Sources this search path's plan named that could not be opened, so this search path answers for none of their
  /// entries.
  pub fn get_skipped(&self) -> &[XraySkippedMount] {
    &self.skipped
  }
}
