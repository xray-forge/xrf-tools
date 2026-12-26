use std::ops::Deref;

use xrf_error::XrfResult;

use crate::pipeline::pipeline_cache::PipelineCache;

/// Pipelines of a pass with the cache generation they were made in, read through `Deref`.
///
/// `T` is one pipeline, an array of them, or a struct naming each. [`Self::refresh`] remakes them after the cache is
/// invalidated, as by a shader reload.
pub struct PipelineSet<T> {
  pipelines: T,
  generation: u64,
}

impl<T> PipelineSet<T> {
  /// Wraps `pipelines` made from `cache` at its current generation.
  pub fn new(cache: &PipelineCache, pipelines: T) -> Self {
    Self {
      pipelines,
      generation: cache.get_generation(),
    }
  }

  /// Remakes the pipelines with `make` once `cache` has been invalidated since they were made.
  ///
  /// # Errors
  ///
  /// Returns the error of `make`, keeping the last pipelines and not trying again until the cache changes.
  pub fn refresh(&mut self, cache: &PipelineCache, make: impl FnOnce() -> XrfResult<T>) -> XrfResult {
    let generation: u64 = cache.get_generation();

    if generation == self.generation {
      return Ok(());
    }

    self.generation = generation;
    self.pipelines = make()?;

    Ok(())
  }
}

impl<T> Deref for PipelineSet<T> {
  type Target = T;

  fn deref(&self) -> &T {
    &self.pipelines
  }
}
