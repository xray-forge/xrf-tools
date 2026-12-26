use std::sync::Arc;

use crate::report::SpriteNotice;

/// Callback for a sprite run's notices, called on the run's own thread, once per notice, in order.
pub type SpriteListener = Arc<dyn Fn(&SpriteNotice) + Send + Sync>;
