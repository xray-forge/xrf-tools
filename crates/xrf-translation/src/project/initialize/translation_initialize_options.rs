use crate::project::events::translation_listener::TranslationListener;

/// Reporting of one initialization run.
#[derive(Default)]
pub struct TranslationInitializeOptions {
  /// Listener that receives the run's events, if any.
  pub listener: Option<TranslationListener>,
}

impl TranslationInitializeOptions {
  /// Sets the listener that receives the run's events, or none.
  #[must_use]
  pub fn with_listener(mut self, listener: Option<TranslationListener>) -> Self {
    self.listener = listener;
    self
  }
}
