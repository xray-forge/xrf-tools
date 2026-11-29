use std::sync::Arc;

use env_filter::Filter;

use crate::levels::log_level_change::LogLevelChange;

/// What the levels set while running come to, changed under the levels' lock: the changes in the order they were made,
/// the filter they make over the start's, and the generation that names that filter.
#[derive(Debug)]
pub(crate) struct LogLevelsState {
  pub(crate) changes: Vec<LogLevelChange>,
  pub(crate) filter: Arc<Filter>,
  pub(crate) generation: u64,
}
