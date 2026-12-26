use std::sync::Arc;

use crate::project::events::GamedataEvent;

/// Callback for the events of a verification, called on the thread that runs it.
pub type GamedataListener = Arc<dyn Fn(&GamedataEvent<'_>) + Send + Sync>;
