use serde::Serialize;
use xrf_report::Report;

use crate::info::dialog_sweep_stats::DialogSweepStats;

/// Report of `dialog info`: its checks beside its stats.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct DialogInfoReport<'a> {
  stats: &'a DialogSweepStats,
  #[serde(flatten)]
  report: &'a Report,
}

impl<'a> DialogInfoReport<'a> {
  /// Creates the report of a sweep from its `stats` and `report`.
  pub(crate) fn new(stats: &'a DialogSweepStats, report: &'a Report) -> Self {
    Self { stats, report }
  }
}
