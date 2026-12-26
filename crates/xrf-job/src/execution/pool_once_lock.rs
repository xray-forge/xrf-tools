use std::sync::OnceLock;

use rayon::ThreadPoolBuilder;

/// Value built once, which workers of a Rayon pool may wait on while its build fans out over Rayon.
///
/// A plain [`OnceLock`] deadlocks there: the building worker takes other jobs while it waits in the build's `join`, and
/// one of them waits on the lock that worker is filling. This lock builds on its own pool while the caller's worker
/// sleeps.
///
/// # Width
///
/// [`Self::new`] builds on a pool as wide as the caller's, so the process can briefly run more threads than its plan.
/// [`Self::single_threaded`] builds on one thread, for a small value built often.
///
/// Called outside any pool, a build takes one thread. When pool workers also wait on the lock, such a caller should ask
/// from inside the pool with `ThreadPool::install`, or they all wait on that one thread.
///
/// # Limits
///
/// Each build starts its pool's threads, so use a plain [`OnceLock`] for a value whose build never reaches Rayon.
/// Inside a build, a plain lock whose own build fans out over Rayon still deadlocks.
pub struct PoolOnceLock<T> {
  cell: OnceLock<T>,
  /// Whether the build's pool is as wide as the caller's instead of one thread.
  is_parallel: bool,
}

impl<T> PoolOnceLock<T> {
  /// Creates an empty lock whose build runs on a pool as wide as the caller's.
  pub const fn new() -> Self {
    Self {
      cell: OnceLock::new(),
      is_parallel: true,
    }
  }

  /// Creates an empty lock whose build runs on one thread.
  pub const fn single_threaded() -> Self {
    Self {
      cell: OnceLock::new(),
      is_parallel: false,
    }
  }

  /// Returns the value if it is built.
  pub fn get(&self) -> Option<&T> {
    self.cell.get()
  }
}

impl<T: Send> PoolOnceLock<T> {
  /// Returns the value, building it with `build` on the first call; calls made during the build wait for it.
  ///
  /// # Panics
  ///
  /// Panics when `build` panics, leaving the value unbuilt.
  pub fn get_or_init(&self, build: impl FnOnce() -> T + Send) -> &T {
    self.cell.get_or_init(|| {
      // Outside any pool no plan limits the build, so it takes one thread.
      let width: usize = match rayon::current_thread_index() {
        Some(_) if self.is_parallel => rayon::current_num_threads(),
        _ => 1,
      };

      Self::build_apart(width, build)
    })
  }

  /// Runs `build` on a new pool of `width` threads.
  fn build_apart(width: usize, build: impl FnOnce() -> T + Send) -> T {
    // `install` from a worker of another pool takes that pool's jobs while it waits, so it is called from a plain
    // thread.
    std::thread::scope(|scope| {
      scope
        .spawn(|| {
          match ThreadPoolBuilder::new()
            .num_threads(width)
            .thread_name(|_| "xrf-once".to_string())
            .build()
          {
            Ok(pool) => pool.install(build),
            // Without a pool, the build's parallel work goes to Rayon's global pool, and can deadlock when that pool's
            // own workers wait here. This happens only when a thread cannot start.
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
