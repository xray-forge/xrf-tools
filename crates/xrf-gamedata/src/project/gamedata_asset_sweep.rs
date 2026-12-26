use xrf_chunk::FormatWidth;
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_report::Finding;

use crate::project::gamedata_asset_sweep_outcome::GamedataAssetSweepOutcome;
use crate::project::gamedata_finding_factory::GamedataFindingFactory;
use crate::project::gamedata_project_verify_options::GamedataProjectVerifyOptions;

/// Verifies many independent items of one kind in parallel, such as assets or config sections.
pub(crate) struct GamedataAssetSweep<'a> {
  options: &'a GamedataProjectVerifyOptions,
}

impl<'a> GamedataAssetSweep<'a> {
  pub(crate) fn new(options: &'a GamedataProjectVerifyOptions) -> Self {
    Self { options }
  }

  /// Runs `verify` over every item and collects the findings in an order independent of scheduling. No item starts
  /// after cancellation, which the caller checks once this returns.
  ///
  /// # Errors
  ///
  /// Returns an error when there are more items than a report can count.
  pub(crate) fn run<T, F>(&self, items: &[T], verify: F) -> XrfResult<GamedataAssetSweepOutcome>
  where
    T: Sync,
    F: Fn(&T) -> Vec<Finding> + Sync,
  {
    let findings_per_item: Vec<Vec<Finding>> = items
      .par_iter()
      .filter(|_| !self.options.job.is_cancelled())
      .map(&verify)
      .collect();

    let invalid_count: usize = findings_per_item.iter().filter(|findings| !findings.is_empty()).count();
    let mut findings: Vec<Finding> = findings_per_item.into_iter().flatten().collect();

    findings.sort_by(GamedataFindingFactory::cmp_by_asset_path_rule_and_message);

    Ok(GamedataAssetSweepOutcome {
      checked_count: u32::narrow(items.len(), "Checked assets")?,
      invalid_count: u32::narrow(invalid_count, "Invalid assets")?,
      findings,
    })
  }
}
