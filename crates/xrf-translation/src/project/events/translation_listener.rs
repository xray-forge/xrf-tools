use std::sync::Arc;

use crate::project::events::translation_event::TranslationEvent;

/// Callback for a translation run's events, called on the run's own thread in the order they happen.
///
/// It is an `Arc`, so the options holding it can be cloned.
pub type TranslationListener = Arc<dyn Fn(&TranslationEvent<'_>) + Send + Sync>;
