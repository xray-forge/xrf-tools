use xrf_renderer_contract::{LoadNode, LoadPrerequisite, LoadPriority, RenderWorkers};

/// One thing read once on the workers and taken once: what its load read, none while it is on its way, once taken,
/// where it read nothing, or where the load ended without answering. Its node is what later loads take as an input.
pub(crate) struct LoaderOnce<T> {
  /// The load on its way or not yet taken, none once taken.
  node: Option<LoadNode<Option<T>>>,
}

impl<T: Send + Sync + 'static> LoaderOnce<T> {
  /// Starts reading it on the workers ahead of their other loads, since what reads once is what others wait for, once
  /// `inputs` settled; `read` answers none where there is nothing to read, a failure logged by it.
  pub(crate) fn spawn(
    workers: &RenderWorkers,
    what: &'static str,
    inputs: &dyn LoadPrerequisite,
    read: impl FnOnce() -> Option<T> + Send + 'static,
  ) -> Self {
    Self {
      node: Some(workers.launch(LoadPriority::Critical, what, &[inputs], read)),
    }
  }

  /// What was read, once its load settled and no other handle reads it; none before, and none after it was taken.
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

  /// Whether its load has not been taken yet.
  pub(crate) fn is_pending(&self) -> bool {
    self.node.is_some()
  }
}
