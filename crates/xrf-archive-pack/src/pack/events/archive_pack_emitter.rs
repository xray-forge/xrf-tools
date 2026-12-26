use crate::pack::events::ArchivePackEvent;

/// Passes a run's events to its listener, if it has one.
pub(crate) struct ArchivePackEmitter<'l> {
  listener: Option<&'l dyn Fn(&ArchivePackEvent<'_>)>,
}

impl<'l> ArchivePackEmitter<'l> {
  pub(crate) fn new(listener: Option<&'l dyn Fn(&ArchivePackEvent<'_>)>) -> Self {
    Self { listener }
  }

  /// Returns whether the run has a listener, so that work needed only for an event can be skipped.
  pub(crate) const fn is_listening(&self) -> bool {
    self.listener.is_some()
  }

  pub(crate) fn emit(&self, event: ArchivePackEvent<'_>) {
    if let Some(listener) = self.listener {
      listener(&event);
    }
  }
}
