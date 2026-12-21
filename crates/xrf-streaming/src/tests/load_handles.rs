use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use xrf_job::testing::create_test_pool;

use crate::dispatch::queued_load::QueuedLoad;
use crate::dispatch::queued_loads::QueuedLoads;
use crate::handle::load_handle_state::LoadHandleState;
use crate::{LoadHandle, LoadNode, LoadPriority, LoadWorkers, StreamingPriority};

const WAIT: Duration = Duration::from_secs(10);

/// A handle within the workers' own at `priority`, its changes reaching no queue.
fn handle(priority: StreamingPriority) -> Arc<LoadHandleState> {
  let state: Arc<LoadHandleState> = Arc::new(LoadHandleState::within(Arc::new(LoadHandleState::root()), Weak::new()));

  state.set_priority(priority);

  state
}

/// Queues a submitted load under `handle`.
fn push(loads: &mut QueuedLoads, handle: &Arc<LoadHandleState>, priority: LoadPriority) {
  loads.push(Arc::clone(handle), priority, true, false, Box::new(|| {}));
}

/// The loads in the order they are handed over, each by its place among those submitted.
fn drain(loads: &mut QueuedLoads) -> Vec<u64> {
  std::iter::from_fn(|| loads.pop(usize::MAX))
    .map(|load: QueuedLoad| load.sequence)
    .collect()
}

#[test]
fn hands_over_a_higher_priority_handles_loads_first_whatever_their_class() {
  let (low, high) = (handle(StreamingPriority::Low), handle(StreamingPriority::High));
  let mut loads: QueuedLoads = QueuedLoads::new(u64::MAX);

  push(&mut loads, &low, LoadPriority::Critical);
  push(&mut loads, &high, LoadPriority::Background);
  push(&mut loads, &high, LoadPriority::Critical);

  assert_eq!(drain(&mut loads), [2, 1, 0]);
}

#[test]
fn keys_waiting_loads_again_once_a_priority_changed() {
  let (first, second) = (handle(StreamingPriority::Normal), handle(StreamingPriority::Normal));
  let mut loads: QueuedLoads = QueuedLoads::new(u64::MAX);

  push(&mut loads, &first, LoadPriority::Normal);
  push(&mut loads, &second, LoadPriority::Normal);
  second.set_priority(StreamingPriority::Highest);
  loads.rekey();

  assert_eq!(drain(&mut loads), [1, 0]);
}

#[test]
fn takes_out_a_released_handles_submitted_loads_and_keeps_its_launched_ones() {
  let released: Arc<LoadHandleState> = handle(StreamingPriority::Normal);
  let mut loads: QueuedLoads = QueuedLoads::new(u64::MAX);

  push(&mut loads, &released, LoadPriority::Normal);
  loads.push(
    Arc::clone(&released),
    LoadPriority::Normal,
    false,
    false,
    Box::new(|| {}),
  );
  released.release();
  loads.rekey();

  assert_eq!(drain(&mut loads), [1]);
  assert_eq!(loads.take_dropped().len(), 1);
}

#[test]
fn runs_a_released_handles_launched_loads_behind_every_held_handle() {
  let (released, kept): (Arc<LoadHandleState>, Arc<LoadHandleState>) =
    (handle(StreamingPriority::Highest), handle(StreamingPriority::Low));
  let mut loads: QueuedLoads = QueuedLoads::new(u64::MAX);

  loads.push(
    Arc::clone(&released),
    LoadPriority::Critical,
    false,
    false,
    Box::new(|| {}),
  );
  push(&mut loads, &kept, LoadPriority::Background);
  released.release();
  loads.rekey();

  assert_eq!(released.get_priority(), StreamingPriority::Lowest);
  assert_eq!(drain(&mut loads), [1, 0]);
}

#[test]
fn a_handle_within_another_follows_its_priority_until_set_and_goes_with_it() {
  let parent: Arc<LoadHandleState> = handle(StreamingPriority::Low);
  let child: LoadHandleState = LoadHandleState::within(Arc::clone(&parent), Weak::new());

  assert_eq!(child.get_priority(), StreamingPriority::Low);

  parent.set_priority(StreamingPriority::High);

  assert_eq!(child.get_priority(), StreamingPriority::High);

  child.set_priority(StreamingPriority::Lowest);
  parent.release();

  assert_eq!(child.get_priority(), StreamingPriority::Lowest);
  assert!(child.is_released());
}

// Loads queued behind a busy worker when their handle goes never run, and those handed to the pool before it went are
// dropped as they start; a load launched under it still settles its node, which other handles may read.
#[test]
fn dropping_a_handle_drops_its_submitted_loads_unrun_and_runs_its_launched_ones() {
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(1)));
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(gate));
  let (started, starts): (Sender<()>, Receiver<()>) = channel();

  workers.submit(LoadPriority::Critical, move || {
    let _ = started.send(());
    let _ = gate.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(WAIT);
  });
  starts.recv_timeout(WAIT).expect("the gate load starts");

  let handle: LoadHandle = workers.create_handle();
  let scoped: LoadWorkers = workers.with_handle(&handle);
  let ran: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));

  for _ in 0..8 {
    let ran: Arc<AtomicU32> = Arc::clone(&ran);

    scoped.submit(LoadPriority::Normal, move || {
      ran.fetch_add(1, Ordering::AcqRel);
    });
  }

  let launched: LoadNode<u32> = scoped.launch(LoadPriority::Normal, "launched", &[], || 7);
  let (finished, done): (Sender<()>, Receiver<()>) = channel();

  drop(handle);
  drop(open);
  workers.submit(LoadPriority::Background, move || {
    let _ = finished.send(());
  });
  done.recv_timeout(WAIT).expect("the last load runs");

  while launched.is_pending() {
    std::thread::yield_now();
  }

  assert_eq!(ran.load(Ordering::Acquire), 0);
  assert_eq!(launched.get(), Some(&7));
}

#[test]
fn runs_a_shown_levels_loads_ahead_of_a_kept_ones_queued_first() {
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(1)));
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(gate));
  let (started, starts): (Sender<()>, Receiver<()>) = channel();
  let order: Arc<Mutex<Vec<&'static str>>> = Arc::new(Mutex::new(Vec::new()));

  // Two loads hold the bound of two in flight, so the rest wait in the queue, keyed again as the priority changes.
  for _ in 0..2 {
    let (gate, started) = (Arc::clone(&gate), started.clone());

    workers.submit(LoadPriority::Critical, move || {
      let _ = started.send(());
      let _ = gate.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(WAIT);
    });
  }

  starts.recv_timeout(WAIT).expect("a gate load starts");

  let (kept, shown): (LoadHandle, LoadHandle) = (workers.create_handle(), workers.create_handle());

  for (handle, name) in [(&kept, "kept"), (&shown, "shown")] {
    let order: Arc<Mutex<Vec<&'static str>>> = Arc::clone(&order);

    workers.with_handle(handle).submit(LoadPriority::Normal, move || {
      order.lock().unwrap_or_else(PoisonError::into_inner).push(name);
    });
  }

  kept.set_priority(StreamingPriority::Low);
  shown.set_priority(StreamingPriority::Highest);
  drop(open);

  while order.lock().unwrap_or_else(PoisonError::into_inner).len() < 2 {
    std::thread::yield_now();
  }

  assert_eq!(*order.lock().unwrap_or_else(PoisonError::into_inner), ["shown", "kept"]);
}
