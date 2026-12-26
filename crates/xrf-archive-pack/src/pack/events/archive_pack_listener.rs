use std::sync::Arc;

use crate::pack::events::ArchivePackEvent;

/// Receiver of a packing run's events, called once per event, in order, on the run's own thread.
pub type ArchivePackListener = Arc<dyn Fn(&ArchivePackEvent<'_>) + Send + Sync>;
