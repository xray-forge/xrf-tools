use xrf_streaming::{LoadNode, LoadPrerequisite, LoadPriority, LoadWorkers};

/// Value read once on the workers and taken once; its node can be an input of later loads.
///
/// It gives `None` while the load runs, after it was taken, and when the load read nothing or was dropped.
pub(crate) struct LoaderOnce<T> {
  /// Load still running or not yet taken.
  node: Option<LoadNode<Option<T>>>,
}

impl<T: Send + Sync + 'static> LoaderOnce<T> {
  /// Starts the read once `inputs` have settled, ahead of the workers' other loads, since those often wait for it.
  ///
  /// `read` returns `None` when there is nothing to read, and logs its own failures.
  pub(crate) fn spawn(
    workers: &LoadWorkers,
    what: &'static str,
    inputs: &dyn LoadPrerequisite,
    read: impl FnOnce() -> Option<T> + Send + 'static,
  ) -> Self {
    Self {
      node: Some(workers.launch(LoadPriority::Critical, what, &[inputs], read)),
    }
  }

  /// Takes the value once its load has settled and no other handle reads it.
  pub(crate) fn take(&mut self) -> Option<T> {
    let node: LoadNode<Option<T>> = self.node.take_if(|node| !node.is_pending())?;
    let what: &'static str = node.get_what();

    match node.into_value() {
      Ok(Some(read)) => read,
      Ok(None) => {
        log::error!("The level's {what} loader stopped without answering");

        None
      }
      Err(node) => {
        self.node = Some(node);

        None
      }
    }
  }

  /// Returns whether the load has not been taken yet.
  pub(crate) fn is_pending(&self) -> bool {
    self.node.is_some()
  }
}
