use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::current_thread_index;
use xrf_job::testing::create_test_pool;

use crate::compile::CompileRun;

#[test]
fn settles_every_index_once_in_order() {
  for lanes in [1, 2, 5] {
    let calls: AtomicUsize = AtomicUsize::new(0);
    let settled: Vec<usize> = create_test_pool(4)
      .install(|| {
        CompileRun::settle_in_lanes(9, lanes, |index| {
          calls.fetch_add(1, Ordering::Relaxed);

          Ok(index * 10)
        })
      })
      .unwrap();

    assert_eq!(settled, (0..9).map(|index| index * 10).collect::<Vec<_>>());
    assert_eq!(calls.load(Ordering::Relaxed), 9);
  }
}

#[test]
fn settles_nothing_for_no_index() {
  let settled: Vec<usize> = create_test_pool(2)
    .install(|| CompileRun::settle_in_lanes(0, 2, Ok))
    .unwrap();

  assert!(settled.is_empty());
}

#[test]
fn stops_taking_indices_at_the_first_error() {
  let taken: Mutex<Vec<usize>> = Mutex::new(Vec::new());
  let settled: XrfResult<Vec<usize>> = create_test_pool(2).install(|| {
    CompileRun::settle_in_lanes(20, 1, |index| {
      taken.lock().unwrap().push(index);

      match index {
        3 => Err(XrfError::invalid("level 3 refused")),
        _ => Ok(index),
      }
    })
  });

  assert_eq!(
    settled.unwrap_err().to_string(),
    XrfError::invalid("level 3 refused").to_string()
  );
  assert_eq!(*taken.lock().unwrap(), [0, 1, 2, 3]);
}

#[test]
fn returns_the_first_error_in_order_from_any_lane() {
  let settled: XrfResult<Vec<usize>> = create_test_pool(4).install(|| {
    CompileRun::settle_in_lanes(20, 2, |index| match index {
      3 | 4 => Err(XrfError::invalid(format!("level {index} refused"))),
      _ => Ok(index),
    })
  });

  assert_eq!(
    settled.unwrap_err().to_string(),
    XrfError::invalid("level 3 refused").to_string()
  );
}

#[test]
fn runs_each_lane_on_a_worker_of_its_own() {
  for (workers, lanes, most) in [(4, 2, 2), (1, 2, 1)] {
    let threads: Mutex<BTreeSet<usize>> = Mutex::new(BTreeSet::new());
    let settled: Vec<usize> = create_test_pool(workers)
      .install(|| {
        CompileRun::settle_in_lanes(12, lanes, |index| {
          threads.lock().unwrap().insert(current_thread_index().unwrap());

          Ok(index)
        })
      })
      .unwrap();

    assert_eq!(settled, (0..12).collect::<Vec<_>>());
    assert!(threads.lock().unwrap().iter().all(|thread| *thread < most));
  }
}
