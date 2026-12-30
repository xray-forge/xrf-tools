use std::sync::Arc;

use xrf_job::testing::create_test_pool;
use xrf_streaming::LoadWorkers;

/// Creates a small separate pool for a test's loaders, as the application gives the renderer its pool.
pub(crate) fn create_workers() -> LoadWorkers {
  LoadWorkers::new(Arc::new(create_test_pool(2)))
}

/// Creates a pool of one worker, on which loads run one after another.
pub(crate) fn create_single_worker() -> LoadWorkers {
  LoadWorkers::new(Arc::new(create_test_pool(1)))
}
