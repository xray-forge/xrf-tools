use crate::patch::events::ArchivePatchEvent;

/// Passes a patch run's events to its listener, if it has one.
pub(crate) struct ArchivePatchEmitter<'l> {
  listener: Option<&'l dyn Fn(&ArchivePatchEvent<'_>)>,
}

impl<'l> ArchivePatchEmitter<'l> {
  pub(crate) fn new(listener: Option<&'l dyn Fn(&ArchivePatchEvent<'_>)>) -> Self {
    Self { listener }
  }

  /// Returns whether the run has a listener.
  pub(crate) const fn is_listening(&self) -> bool {
    self.listener.is_some()
  }

  pub(crate) fn emit(&self, event: ArchivePatchEvent<'_>) {
    if let Some(listener) = self.listener {
      listener(&event);
    }
  }
}
