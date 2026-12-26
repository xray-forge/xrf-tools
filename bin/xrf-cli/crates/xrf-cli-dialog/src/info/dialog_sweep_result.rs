use std::time::Duration;

use xrf_report::Report;

use crate::info::dialog_sweep_stats::DialogSweepStats;

/// Result of a sweep: the report and the counts behind it.
#[derive(Debug)]
pub(crate) struct DialogSweepResult {
  pub stats: DialogSweepStats,
  pub duration: Duration,
  pub report: Report,
}
