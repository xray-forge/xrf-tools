use std::sync::Arc;

use crate::project::verify::ltx_verify_event::LtxVerifyEvent;

/// Listener of a verification's events, called on the run's own thread, once per event, in order.
pub type LtxVerifyListener = Arc<dyn Fn(&LtxVerifyEvent<'_>) + Send + Sync>;
