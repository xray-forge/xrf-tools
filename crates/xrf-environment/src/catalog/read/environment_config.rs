use std::sync::Arc;

use xrf_ltx::{Ltx, LtxProvenance, LtxResolution};

/// One resolved environment config, with its logical path.
pub(crate) struct EnvironmentConfig {
  pub file: String,
  pub resolution: Arc<LtxResolution>,
}

impl EnvironmentConfig {
  pub(crate) fn get_ltx(&self) -> &Ltx {
    &self.resolution.ltx
  }

  /// Returns the origin of each key, where the read recorded it.
  pub(crate) fn get_provenance(&self) -> Option<&LtxProvenance> {
    Some(&self.resolution.provenance).filter(|provenance| !provenance.is_empty())
  }
}
