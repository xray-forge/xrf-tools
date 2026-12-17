use std::num::NonZeroUsize;
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_job::parallel::ThreadPool;
use xrf_job::{ExecutionPlan, ExecutionRequest};

use crate::tauri_result::TauriResult;

/// The one pool this application runs bounded work on, and the plan describing it.
///
/// One pool for the process rather than one per job. A pool per job would multiply the plan by however many jobs happen
/// to be running, so unpacking two archives at once would ask for twice the machine and three at once for three times
/// it — a width nobody chose and nothing states. Rayon steals work across whatever is queued, so jobs sharing this pool
/// interleave rather than queue behind each other, and the total stays what the plan says however many are alive.
pub struct ExecutionState {
  plan: ExecutionPlan,
  pool: Arc<ThreadPool>,
}

impl ExecutionState {
  /// Resolves `request` against this host and starts the pool it describes.
  ///
  /// # Errors
  ///
  /// Returns an error when the threads cannot be started, which leaves the application with nothing to run bounded work
  /// on and is therefore a startup failure rather than something to recover from per command.
  pub fn new(request: ExecutionRequest) -> XrfResult<Self> {
    let plan: ExecutionPlan = request.resolve();

    Ok(Self {
      plan,
      pool: Arc::new(plan.build_pool()?),
    })
  }

  /// The width every job on this pool shares.
  pub const fn get_plan(&self) -> &ExecutionPlan {
    &self.plan
  }

  /// Runs synchronous work off the executor and inside this application's pool.
  ///
  /// # Errors
  ///
  /// Returns an error when the blocking thread panics or is cancelled before answering.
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

  /// Runs work that mostly waits on another thread, the render thread's answers say, off the executor and outside the
  /// pool: that thread may need the pool's workers to answer. It has a worker of its own, so what it computes between
  /// its waits adds one thread to the pool's, however wide that work would fan out.
  ///
  /// # Errors
  ///
  /// Returns an error when its worker cannot be started, or the blocking thread panics or is cancelled before
  /// answering.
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

  /// A handle on the pool, for the callers that install into it or spawn on it themselves.
  pub fn get_pool(&self) -> Arc<ThreadPool> {
    Arc::clone(&self.pool)
  }
}
