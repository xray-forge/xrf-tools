use xrf_renderer_contract::{LoadPrerequisite, RenderWorkers};

use crate::level::loading::loader_once::LoaderOnce;

/// One thing read once on the workers and kept: its loader's answer taken once (`LoaderOnce`), then what it read,
/// none where it read nothing or ended without answering.
pub(crate) struct LoaderSlot<T> {
  loader: LoaderOnce<T>,
  value: Option<T>,
}

impl<T: Send + Sync + 'static> LoaderSlot<T> {
  /// Starts reading it on the workers once `inputs` settled.
  pub(crate) fn spawn(
    workers: &RenderWorkers,
    what: &'static str,
    inputs: &dyn LoadPrerequisite,
    read: impl FnOnce() -> Option<T> + Send + 'static,
  ) -> Self {
    Self {
      loader: LoaderOnce::spawn(workers, what, inputs, read),
      value: None,
    }
  }

  /// What was read, taking the loader's answer once it is in; none while it is on its way or where it is not to be had.
  pub(crate) fn poll(&mut self) -> Option<&T> {
    if let Some(value) = self.loader.take() {
      self.value = Some(value);
    }

    self.value.as_ref()
  }

  /// Whether its loader has not answered yet.
  pub(crate) fn is_pending(&self) -> bool {
    self.loader.is_pending()
  }
}
