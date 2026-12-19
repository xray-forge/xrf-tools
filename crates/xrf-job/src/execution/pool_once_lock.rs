use std::sync::OnceLock;

use rayon::ThreadPoolBuilder;

/// A value built once and shared, which workers of a Rayon pool may wait on while its build fans out over Rayon.
///
/// A plain [`OnceLock`] deadlocks there. A worker waiting inside the build's `join` takes other jobs of its pool, and a
/// job that waits on the lock its own thread is filling never returns. This lock runs the build on a pool of its own,
/// which takes only the build's work, while the caller's worker sleeps without taking jobs.
///
/// # Width
///
/// [`Self::new`] makes the build's pool as wide as the caller's, so a large build keeps its parallelism on the cores its
/// waiting workers leave idle. Where other workers of the caller's pool stay busy meanwhile, the process runs more
/// threads than its plan until the build ends. [`Self::single_threaded`] builds on one thread, for a value built often
/// whose build is small, where starting a pool would cost more than the build. Called off every pool, a build takes one
/// thread, as no plan bounds it; a thread off every pool that reaches an empty lock pool workers also wait on so makes
/// them wait on one thread's build, and asks from inside the pool (`ThreadPool::install`) instead.
///
/// # Costs and limits
///
/// Each build starts its pool's threads, so a value whose build never reaches Rayon keeps a plain [`OnceLock`]. Inside
/// a build, a plain lock whose own build fans out over Rayon deadlocks on this pool as on any other.
pub struct PoolOnceLock<T> {
  cell: OnceLock<T>,
  /// Whether the build takes a pool as wide as the caller's, rather than one thread.
  is_parallel: bool,
}

impl<T> PoolOnceLock<T> {
  /// An empty lock whose build fans out over a pool as wide as the caller's.
  pub const fn new() -> Self {
    Self {
      cell: OnceLock::new(),
      is_parallel: true,
    }
  }

  /// An empty lock whose build runs on one thread, for a value built many times over whose build is small.
  pub const fn single_threaded() -> Self {
    Self {
      cell: OnceLock::new(),
      is_parallel: false,
    }
  }

  /// The value, once built.
  pub fn get(&self) -> Option<&T> {
    self.cell.get()
  }
}

impl<T: Send> PoolOnceLock<T> {
  /// The value, built by `build` the first time anything asks; an ask made while it is built waits for it, from a
  /// worker of any pool or from none.
  ///
  /// # Panics
  ///
  /// Panics where `build` panics, as [`OnceLock::get_or_init`] does, leaving the value unbuilt.
  pub fn get_or_init(&self, build: impl FnOnce() -> T + Send) -> &T {
    self.cell.get_or_init(|| {
      // Off every pool no plan bounds the build, so it takes one thread there as a small build does.
      let width: usize = match rayon::current_thread_index() {
        Some(_) if self.is_parallel => rayon::current_num_threads(),
        _ => 1,
      };

      Self::build_apart(width, build)
    })
  }

  /// Builds on a pool of `width` threads of its own.
  fn build_apart(width: usize, build: impl FnOnce() -> T + Send) -> T {
    // `install` from a worker of another pool waits by taking that pool's jobs, so it is called from a plain thread.
    std::thread::scope(|scope| {
      scope
        .spawn(|| {
          match ThreadPoolBuilder::new()
            .num_threads(width)
            .thread_name(|_| "xrf-once".to_string())
            .build()
          {
            Ok(pool) => pool.install(build),
            // Off every pool, the build's parallel work goes to Rayon's global pool. Where that pool's own workers are
            // what wait here, it can deadlock as an unmarked build would; only a thread that cannot start leaves it so.
            Err(error) => {
              log::warn!("Building a shared value on Rayon's global pool, as no thread of its own starts: {error}");

              build()
            }
          }
        })
        .join()
        .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    })
  }
}

impl<T> Default for PoolOnceLock<T> {
  fn default() -> Self {
    Self::new()
  }
}
