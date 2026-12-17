use std::num::NonZeroUsize;
use std::sync::Mutex;
use std::thread;

use xrf_collections::HashSet;
use xrf_job::{ExecutionOrigin, ExecutionRequest, parallel};

use crate::execution::execution_state::ExecutionState;

fn new_state_bounded_to(workers: usize) -> ExecutionState {
  ExecutionState::new(ExecutionRequest::Workers(
    NonZeroUsize::new(workers).expect("test worker counts are not zero"),
  ))
  .expect("the pool starts")
}

#[test]
fn resolves_the_plan_it_was_asked_for() {
  let execution: ExecutionState = new_state_bounded_to(3);

  assert_eq!(execution.get_plan().get_workers().get(), 3);
  assert_eq!(execution.get_plan().get_origin(), ExecutionOrigin::Requested);
}

/// The guarantee the shared pool exists for: concurrent jobs share one budget rather than each taking a whole one.
#[test]
fn bounds_every_concurrent_job_to_one_shared_budget() {
  const WORKERS: usize = 3;
  const JOBS: usize = 8;

  let execution: ExecutionState = new_state_bounded_to(WORKERS);
  let widths: Mutex<Vec<usize>> = Mutex::new(Vec::new());
  let workers: Mutex<HashSet<thread::ThreadId>> = Mutex::new(HashSet::new());

  thread::scope(|jobs| {
    for _ in 0..JOBS {
      jobs.spawn(|| {
        execution.get_pool().install(|| {
          widths
            .lock()
            .expect("widths are not poisoned")
            .push(parallel::current_num_threads());

          // Named on every worker the pool actually used for this job, so the set below is the real thread population
          // rather than whichever one happened to answer first.
          execution.get_pool().broadcast(|_| {
            workers
              .lock()
              .expect("workers are not poisoned")
              .insert(thread::current().id());
          });
        });
      });
    }
  });

  let widths: Vec<usize> = widths.into_inner().expect("widths are not poisoned");

  assert_eq!(widths.len(), JOBS, "every job ran");
  assert!(
    widths.iter().all(|width| *width == WORKERS),
    "every job saw the plan's width, got {widths:?}"
  );

  let workers: HashSet<thread::ThreadId> = workers.into_inner().expect("workers are not poisoned");

  assert_eq!(
    workers.len(),
    WORKERS,
    "{JOBS} concurrent jobs ran on {} threads, which is not one shared pool of {WORKERS}",
    workers.len()
  );
}

/// A run that waits neither holds a worker of the shared pool nor fans out on a pool the plan knows nothing of.
#[test]
fn gives_work_that_waits_one_worker_of_its_own() {
  let execution: ExecutionState = new_state_bounded_to(3);
  let (width, is_shared): (usize, bool) = tauri::async_runtime::block_on(execution.run_waiting("Waiting", || {
    (
      parallel::current_num_threads(),
      thread::current()
        .name()
        .is_some_and(|name| name.starts_with("xrf-worker")),
    )
  }))
  .expect("the work answers");

  assert_eq!(width, 1);
  assert!(!is_shared, "work that waits holds no worker of the shared pool");
}
