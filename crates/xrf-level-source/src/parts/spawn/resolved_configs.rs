use std::sync::Arc;
use std::time::Duration;

use xrf_ltx::LtxResolution;

/// Resolved `system.ltx` of the game, and the time it took.
pub(crate) struct ResolvedConfigs {
  pub resolution: Arc<LtxResolution>,
  pub read_in: Duration,
}
