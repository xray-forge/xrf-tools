use std::sync::Arc;

use xrf_job::testing::create_test_pool;
use xrf_streaming::LoadWorkers;

pub(crate) fn create_workers() -> LoadWorkers {
  LoadWorkers::new(Arc::new(create_test_pool(2)))
}
