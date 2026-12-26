use std::num::NonZeroUsize;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_job::parallel::ThreadPool;
use xrf_job::{ExecutionPlan, ExecutionRequest};

use crate::tauri_result::TauriResult;

/// Worker pool all bounded work of the application runs on, with the plan that sized it.
///
/// All jobs share the pool, so the total width stays within the plan regardless of the number of running jobs. Rayon
/// interleaves their work instead of queueing whole jobs.
pub struct ExecutionState {
  plan: ExecutionPlan,
  pool: Arc<ThreadPool>,
}

impl ExecutionState {
  /// Resolves `request` against this machine and starts the pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the threads cannot be started, which the application treats as a failed startup.
  pub fn new(request: ExecutionRequest) -> XrfResult<Self> {
    let plan: ExecutionPlan = request.resolve();

    Ok(Self {
      plan,
      pool: Arc::new(plan.build_pool()?),
    })
  }

  /// Returns the plan that sized the pool.
  pub const fn get_plan(&self) -> &ExecutionPlan {
    &self.plan
  }

  /// Runs synchronous work on the pool, off the async executor. `what` names the work in errors.
  ///
  /// # Errors
  ///
  /// Returns an error when the blocking thread panics or is cancelled before it finishes.
  pub async fn run_blocking<T, F>(&self, what: &str, work: F) -> TauriResult<T>
  where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
  {
    let pool: Arc<ThreadPool> = self.get_pool();

    tauri::async_runtime::spawn_blocking(move || pool.install(work))
      .await
      .map_err(|error| format!("{what} did not finish: {error}"))
  }

  /// Runs work that mostly waits on another thread, such as the render thread, off the executor and outside the pool,
  /// whose workers that thread may need.
  ///
  /// The work gets one worker, so its own computation adds a single thread however wide it would fan out.
  ///
  /// # Errors
  ///
  /// Returns an error when the worker cannot be started, or the blocking thread panics or is cancelled before it
  /// finishes.
  pub async fn run_waiting<T, F>(&self, what: &str, work: F) -> TauriResult<T>
  where
    F: FnOnce() -> T + Send + 'static,
    T: Send + 'static,
  {
    let worker: ThreadPool = ExecutionRequest::Workers(NonZeroUsize::MIN)
      .resolve()
      .build_pool_with("xrf-waiting", |_| {})?;

    tauri::async_runtime::spawn_blocking(move || worker.install(work))
      .await
      .map_err(|error| format!("{what} did not finish: {error}"))
  }

  /// Returns the pool, for callers that install into it or spawn on it.
  pub fn get_pool(&self) -> Arc<ThreadPool> {
    Arc::clone(&self.pool)
  }
}
