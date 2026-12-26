use xrf_report::Finding;

/// Result of a sweep: the items checked, the items with a finding, and the findings ordered by asset.
pub(crate) struct GamedataAssetSweepOutcome {
  pub(crate) checked_count: u32,
  pub(crate) invalid_count: u32,
  pub(crate) findings: Vec<Finding>,
}
