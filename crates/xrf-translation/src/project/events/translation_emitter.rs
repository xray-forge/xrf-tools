use crate::project::events::translation_event::TranslationEvent;
use crate::project::events::translation_listener::TranslationListener;

/// Sender of a run's events to the listener in its options, if any.
pub(crate) struct TranslationEmitter<'l> {
  listener: Option<&'l TranslationListener>,
}

impl<'l> TranslationEmitter<'l> {
  /// Creates an emitter for `options.listener.as_ref()`.
  pub(crate) fn of(listener: Option<&'l TranslationListener>) -> Self {
    Self { listener }
  }

  /// Returns whether there is a listener, to skip building a costly event.
  pub(crate) const fn is_listening(&self) -> bool {
    self.listener.is_some()
  }

  pub(crate) fn emit(&self, event: TranslationEvent<'_>) {
    if let Some(listener) = self.listener {
      listener(&event);
    }
  }
}
