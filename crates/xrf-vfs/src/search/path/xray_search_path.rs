use xrf_error::XrfResult;

use crate::mount::XraySkippedMount;
use crate::search::XrayLookupScope;

/// Labelled scope of a search: a named group of mounts searched together.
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

  /// Creates the search path of a mounted plan, with the sources the plan could not open.
  pub(crate) fn planned(label: impl Into<String>, scope: XrayLookupScope, skipped: Vec<XraySkippedMount>) -> Self {
    Self {
      label: label.into(),
      scope,
      skipped,
    }
  }

  /// Restricts this search path to the logical subtree `prefix`, replacing its own prefix.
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

  /// Returns the planned sources that could not be opened, whose entries this search path therefore lacks.
  pub fn get_skipped(&self) -> &[XraySkippedMount] {
    &self.skipped
  }
}
