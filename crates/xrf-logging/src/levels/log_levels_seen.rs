use std::sync::Arc;

use env_filter::Filter;

/// The filter a logging thread last took from the levels, kept by that thread with the generation naming it, so a
/// record is decided with no lock while the generation it reads still matches.
pub(crate) struct LogLevelsSeen {
  pub(crate) generation: u64,
  pub(crate) filter: Arc<Filter>,
}
