use std::time::Duration;

use xrf_report::Report;

use crate::verify::level_ai_graph_stats::LevelAiGraphStats;

/// Report of an AI map check and its counts, absent when the level has no map or it could not be read.
#[derive(Debug)]
pub struct LevelAiGraphVerifyResult {
  pub stats: Option<LevelAiGraphStats>,
  pub duration: Duration,
  pub report: Report,
}
