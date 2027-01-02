use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers};

/// Content of a scene being built on a loader thread, so the render thread only takes the built one. Content staged
/// again replaces what is still being built.
pub struct SceneContentStaging<T> {
  node: Option<LoadNode<T>>,
}

impl<T> Default for SceneContentStaging<T> {
  fn default() -> Self {
    Self { node: None }
  }
}

impl<T: Send + Sync + 'static> SceneContentStaging<T> {
  /// Builds the part on `workers` with `build`, named `what` in logs and captures.
  pub fn stage(&mut self, workers: &LoadWorkers, what: &'static str, build: impl FnOnce() -> T + Send + 'static) {
    self.node = Some(workers.launch(LoadPriority::Normal, what, &[], build));
  }

  /// Drops the part being built, so it is never taken.
  pub fn cancel(&mut self) {
    self.node = None;
  }

  /// Returns whether a part is staged and not taken yet.
  pub fn is_staged(&self) -> bool {
    self.node.is_some()
  }

  /// Takes the part once it is built; `None` before, and when none is staged.
  pub fn take(&mut self) -> Option<T> {
    let node: LoadNode<T> = self.node.take_if(|node| !node.is_pending())?;

    // Its loader may hold it a moment longer, in which case the next frame takes it.
    match node.into_value() {
      Ok(part) => part,
      Err(node) => {
        self.node = Some(node);

        None
      }
    }
  }
}
