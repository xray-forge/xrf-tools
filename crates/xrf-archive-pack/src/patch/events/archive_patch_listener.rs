use std::sync::Arc;

use crate::patch::events::ArchivePatchEvent;

/// Receiver of a patch run's events, called once per event, in order, on the run's own thread.
pub type ArchivePatchListener = Arc<dyn Fn(&ArchivePatchEvent<'_>) + Send + Sync>;
