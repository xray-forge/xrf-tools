use std::sync::{Arc, OnceLock};

use xrf_ltx::LtxResolution;
use xrf_ltx_inspect::{LtxAnchoredFinding, LtxResolvedIndex};
use xrf_vfs::XrayLogicalPath;

/// Resolution of one entry point with its section index and findings, each computed once.
///
/// When two readers race, the first result is kept.
pub struct ConfigsResolvedRoot {
  pub entry: XrayLogicalPath,
  pub resolution: Arc<LtxResolution>,
  /// Whether the resolution records field origins.
  pub is_explained: bool,
  /// Every section of the root by name and with counts, once indexed.
  index: OnceLock<Arc<LtxResolvedIndex>>,
  /// Findings of the root, once verified; verifying walks every section.
  findings: OnceLock<Arc<Vec<LtxAnchoredFinding>>>,
}

impl ConfigsResolvedRoot {
  /// Creates a root whose resolution records every field's origin.
  pub fn explained(entry: XrayLogicalPath, resolution: LtxResolution) -> Self {
    Self::held(entry, Arc::new(resolution), true)
  }

  /// Creates a root without origins, sharing the resolution the project holds.
  pub fn plain(entry: XrayLogicalPath, resolution: Arc<LtxResolution>) -> Self {
    Self::held(entry, resolution, false)
  }

  fn held(entry: XrayLogicalPath, resolution: Arc<LtxResolution>, is_explained: bool) -> Self {
    Self {
      entry,
      findings: OnceLock::new(),
      index: OnceLock::new(),
      is_explained,
      resolution,
    }
  }

  /// Returns the index, if already built.
  pub fn get_index(&self) -> Option<Arc<LtxResolvedIndex>> {
    self.index.get().cloned()
  }

  /// Keeps an index and returns the one kept.
  pub fn hold_index(&self, index: Arc<LtxResolvedIndex>) -> Arc<LtxResolvedIndex> {
    Arc::clone(self.index.get_or_init(|| index))
  }

  /// Returns the findings, if the root was already verified.
  pub fn get_findings(&self) -> Option<Arc<Vec<LtxAnchoredFinding>>> {
    self.findings.get().cloned()
  }

  /// Keeps findings and returns the ones kept.
  pub fn hold_findings(&self, findings: Arc<Vec<LtxAnchoredFinding>>) -> Arc<Vec<LtxAnchoredFinding>> {
    Arc::clone(self.findings.get_or_init(|| findings))
  }
}
