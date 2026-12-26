use xrf_streaming::{LoadPrerequisite, LoadWorkers};

use crate::level::loading::loader_once::LoaderOnce;

/// Value read once on the workers and kept; `None` when the load read nothing or was dropped.
pub(crate) struct LoaderSlot<T> {
  loader: LoaderOnce<T>,
  value: Option<T>,
}

impl<T: Send + Sync + 'static> LoaderSlot<T> {
  /// Starts the read on the workers once `inputs` have settled.
  pub(crate) fn spawn(
    workers: &LoadWorkers,
    what: &'static str,
    inputs: &dyn LoadPrerequisite,
    read: impl FnOnce() -> Option<T> + Send + 'static,
  ) -> Self {
    Self {
      loader: LoaderOnce::spawn(workers, what, inputs, read),
      value: None,
    }
  }

  /// Returns the value, taking it from the loader once it is read; `None` before that or when there is none.
  pub(crate) fn poll(&mut self) -> Option<&T> {
    if let Some(value) = self.loader.take() {
      self.value = Some(value);
    }

    self.value.as_ref()
  }

  /// Returns whether the load is still running.
  pub(crate) fn is_pending(&self) -> bool {
    self.loader.is_pending()
  }
}
