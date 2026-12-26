use std::num::NonZeroUsize;

use rayon::{ThreadPool, ThreadPoolBuilder};
use serde::Serialize;
use xrf_error::{XrfError, XrfResult};

use crate::execution::ExecutionOrigin;

/// Resolved limit on the workers one operation may use, made only by [`crate::ExecutionRequest::resolve`].
///
/// The count is a ceiling on the whole operation. Install the plan's pool once around it, and all nested parallel work
/// runs on that pool.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecutionPlan {
  workers: NonZeroUsize,
  origin: ExecutionOrigin,
}

impl ExecutionPlan {
  pub(crate) fn new(workers: NonZeroUsize, origin: ExecutionOrigin) -> Self {
    Self { workers, origin }
  }

  /// Returns the most workers the operation may run at once; one means a sequential run.
  pub fn get_workers(&self) -> NonZeroUsize {
    self.workers
  }

  pub fn get_origin(&self) -> ExecutionOrigin {
    self.origin
  }

  /// Builds the plan's pool, for a caller that keeps one pool across several operations.
  ///
  /// One pool per concurrent job would multiply the plan by the number of jobs.
  ///
  /// # Errors
  ///
  /// Returns an error when the threads cannot be started.
  pub fn build_pool(&self) -> XrfResult<ThreadPool> {
    self.build_pool_with("xrf-worker", |_| {})
  }

  /// Builds the plan's pool with threads named `{name}-{index}`, each running `on_start` with its index before any
  /// work.
  ///
  /// Use `on_start` to place or prioritize the workers.
  ///
  /// # Errors
  ///
  /// Returns an error when the threads cannot be started.
  pub fn build_pool_with(
    &self,
    name: &'static str,
    on_start: impl Fn(usize) + Send + Sync + 'static,
  ) -> XrfResult<ThreadPool> {
    ThreadPoolBuilder::new()
      .num_threads(self.get_workers().get())
      .thread_name(move |index| format!("{name}-{index}"))
      .start_handler(on_start)
      .build()
      .map_err(|error| XrfError::internal(format!("cannot start {} worker(s): {error}", self.get_workers())))
  }

  /// Runs `operation` in a new pool of this plan, for a process that runs one operation.
  ///
  /// Parallel work nested inside, including a dependency's own Rayon calls, runs on this pool and not on the global
  /// one.
  ///
  /// # Errors
  ///
  /// Returns an error when the threads cannot be started; `operation` does not run then.
  pub fn install<R, F>(&self, operation: F) -> XrfResult<R>
  where
    F: FnOnce() -> R + Send,
    R: Send,
  {
    Ok(self.build_pool()?.install(operation))
  }
}
