//! Thread pools for tests.

use rayon::{ThreadPool, ThreadPoolBuilder};

/// Name prefix of a test pool's threads, so a test can recognize them.
pub const TEST_WORKER_NAME: &str = "xrf-test-worker";

/// Creates a pool of `workers` threads, named `TEST_WORKER_NAME-<index>`.
///
/// # Panics
///
/// Panics when the threads cannot be started.
pub fn create_test_pool(workers: usize) -> ThreadPool {
  ThreadPoolBuilder::new()
    .num_threads(workers)
    .thread_name(|index| format!("{TEST_WORKER_NAME}-{index}"))
    .build()
    .expect("a test pool starts")
}
