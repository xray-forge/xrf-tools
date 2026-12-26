use xrf_error::XrfResult;

use crate::pipeline::pipeline_cache::PipelineCache;
use crate::pipeline::pipeline_set::PipelineSet;

/// Pipelines made on a pass's first draw, then remade as a [`PipelineSet`] is.
///
/// A refused first attempt is not repeated until the cache changes, so a broken shader is not compiled every frame.
pub struct LazyPipeline<T> {
  set: Option<PipelineSet<T>>,
  /// Cache generation in which the first attempt was refused; `None` once the pipelines are made.
  refused: Option<u64>,
}

impl<T> Default for LazyPipeline<T> {
  fn default() -> Self {
    Self {
      set: None,
      refused: None,
    }
  }
}

impl<T> LazyPipeline<T> {
  /// Makes the pipelines with `make` on the first call, and again once `cache` has been invalidated.
  ///
  /// # Errors
  ///
  /// Returns `make`'s error once per cache generation; later calls return `Ok` with nothing made, or with the last
  /// pipelines kept when a remake was refused.
  pub fn ask(&mut self, cache: &PipelineCache, make: impl FnOnce() -> XrfResult<T>) -> XrfResult {
    if let Some(set) = &mut self.set {
      return set.refresh(cache, make);
    }

    let generation: u64 = cache.get_generation();

    if self.refused == Some(generation) {
      return Ok(());
    }

    match make() {
      Ok(pipelines) => {
        self.set = Some(PipelineSet::new(cache, pipelines));
        self.refused = None;

        Ok(())
      }
      Err(error) => {
        self.refused = Some(generation);

        Err(error)
      }
    }
  }

  /// Returns the pipelines, or `None` before a successful `ask`.
  pub fn get(&self) -> Option<&T> {
    self.set.as_deref()
  }
}
