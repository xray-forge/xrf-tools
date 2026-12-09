use std::sync::Arc;
use std::time::Duration;

use xrf_ltx::LtxResolution;

/// The game's `system.ltx` resolved, and how long that took.
pub(crate) struct ResolvedConfigs {
  pub resolution: Arc<LtxResolution>,
  pub read_in: Duration,
}
