use std::time::Duration;

use xrf_report::Report;

use crate::commands::dialog::info::dialog_sweep_stats::DialogSweepStats;

/// Outcome of a sweep: a finalized report and the counts behind it.
#[derive(Debug)]
pub(crate) struct DialogSweepResult {
  pub stats: DialogSweepStats,
  pub duration: Duration,
  pub report: Report,
}
