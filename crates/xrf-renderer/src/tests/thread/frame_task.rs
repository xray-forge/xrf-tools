use std::sync::mpsc;
use std::time::Duration;

use xrf_job::testing::TEST_WORKER_NAME;
use xrf_renderer_contract::{LoadPriority, RenderWorkers};

use crate::tests::support::test_workers::create_workers;
use crate::thread::frame_task::FrameTask;

/// Longer than any of these waits should take, so a broken contract fails rather than hangs.
const WAIT: Duration = Duration::from_secs(5);

/// Who ran a task: whether it was told it may spread over the pool, and the name of the thread it ran on.
fn report(is_parallel: bool) -> (bool, Option<String>) {
  (is_parallel, std::thread::current().name().map(str::to_owned))
}

/// Holds both of the test pool's workers until the senders it answers are dropped, so neither takes what is offered
/// meanwhile.
fn hold_workers(workers: &RenderWorkers) -> Vec<mpsc::Sender<()>> {
  let mut releases: Vec<mpsc::Sender<()>> = Vec::new();
  let (started_sender, started) = mpsc::channel::<()>();

  for _ in 0..2 {
    let (release, held) = mpsc::channel::<()>();
    let started_sender: mpsc::Sender<()> = started_sender.clone();

    releases.push(release);
    workers.submit(LoadPriority::Normal, move || {
      let _ = started_sender.send(());
      let _ = held.recv_timeout(WAIT);
    });
  }

  for _ in 0..2 {
    started.recv_timeout(WAIT).expect("a worker holds");
  }

  releases
}

#[test]
fn a_task_no_worker_took_runs_on_the_thread_joining_it() {
  let workers: RenderWorkers = create_workers();
  let releases: Vec<mpsc::Sender<()>> = hold_workers(&workers);
  let task: FrameTask<(bool, Option<String>)> = FrameTask::start(workers.get_pool(), report);
  let (is_parallel, thread) = task.join().expect("the task answers");

  drop(releases);

  assert!(!is_parallel);
  assert!(!thread.is_some_and(|name| name.starts_with(TEST_WORKER_NAME)));
}

#[test]
fn a_task_a_worker_took_is_waited_for() {
  let workers: RenderWorkers = create_workers();
  let (taken_sender, taken) = mpsc::channel::<()>();
  let task: FrameTask<(bool, Option<String>)> = FrameTask::start(workers.get_pool(), move |is_parallel| {
    let _ = taken_sender.send(());

    std::thread::sleep(Duration::from_millis(20));

    report(is_parallel)
  });

  taken.recv_timeout(WAIT).expect("a worker takes the task");

  let (is_parallel, thread) = task.join().expect("the task answers");

  assert!(is_parallel);
  assert!(thread.is_some_and(|name| name.starts_with(TEST_WORKER_NAME)));
}

// The work is let go with the task, so the worker reaching it later finds nothing to run and its sender is gone.
#[test]
fn a_task_dropped_before_a_worker_took_it_never_runs() {
  let workers: RenderWorkers = create_workers();
  let releases: Vec<mpsc::Sender<()>> = hold_workers(&workers);
  let (ran_sender, ran) = mpsc::channel::<()>();
  let task: FrameTask<()> = FrameTask::start(workers.get_pool(), move |_| {
    let _ = ran_sender.send(());
  });

  drop(task);
  drop(releases);

  assert_eq!(ran.recv_timeout(WAIT), Err(mpsc::RecvTimeoutError::Disconnected));
}
