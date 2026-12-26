use crate::dialect::{LtxFieldOrigin, LtxProvenance, LtxResolutionDiagnostic};
use crate::ltx::Ltx;

/// Result of resolving one root: the config, the origins of its fields, and diagnostics.
#[derive(Debug, Default)]
pub struct LtxResolution {
  pub ltx: Ltx,
  /// Origins of the resolved fields, empty unless [`crate::LtxResolveRequest::with_provenance`] was passed.
  pub provenance: LtxProvenance,
  /// Findings of the dialect that are not failures.
  pub diagnostics: Vec<LtxResolutionDiagnostic>,
}

impl LtxResolution {
  /// Creates a resolution with no provenance or diagnostics.
  pub fn new_plain(ltx: Ltx) -> Self {
    Self {
      diagnostics: Vec::new(),
      ltx,
      provenance: LtxProvenance::default(),
    }
  }

  /// Returns the origin of one field, when this resolution recorded it.
  pub fn get_origin(&self, section: &str, key: &str) -> Option<&LtxFieldOrigin> {
    self.provenance.get(section, key)
  }
}
