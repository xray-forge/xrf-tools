use std::sync::Arc;

use env_filter::Filter;

/// Filter a logging thread cached with its generation, used lock-free while the generation matches.
pub(crate) struct LogLevelsSeen {
  pub(crate) generation: u64,
  pub(crate) filter: Arc<Filter>,
}
