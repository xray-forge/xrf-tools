use std::sync::Arc;

use env_filter::Filter;

use crate::levels::log_level_change::LogLevelChange;

/// Runtime level state under the levels' lock: changes in order, the resulting filter and its generation.
#[derive(Debug)]
pub(crate) struct LogLevelsState {
  pub(crate) changes: Vec<LogLevelChange>,
  pub(crate) filter: Arc<Filter>,
  pub(crate) generation: u64,
}
