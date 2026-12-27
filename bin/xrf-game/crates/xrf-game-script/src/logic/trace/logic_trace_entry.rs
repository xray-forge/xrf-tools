use crate::logic::trace::failed_condition::FailedCondition;
use crate::logic::trace::logic_stats::LogicStats;

/// What tools are told of one rule or transition since the game's start or load.
#[derive(Clone, Debug, Default)]
pub struct LogicTraceEntry {
  pub stats: LogicStats,
  /// Tick at which it last ran its actions.
  pub last_fired: Option<u64>,
  /// Its latest evaluation, if that was for an event and its condition did not hold. Any other can be evaluated again.
  pub failed: Option<FailedCondition>,
}
