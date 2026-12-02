use serde::Serialize;
use xrf_report::Report;

use crate::commands::dialog::info::dialog_sweep_stats::DialogSweepStats;

/// What `dialog info` found and counted: its checks as every verify command reports them, beside its stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogInfoReport<'a> {
  stats: &'a DialogSweepStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> DialogInfoReport<'a> {
  /// The report of a sweep that counted `stats` and found `report`.
  pub(crate) fn new(stats: &'a DialogSweepStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
