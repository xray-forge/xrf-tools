use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use xrf_job::testing::create_test_pool;

use crate::{LoadPriority, RenderWorkers};

const WAIT: Duration = Duration::from_secs(10);

// Other work on the pool waits behind two rounds of loads at most, however many are queued: the dispatch hands them
// over from outside the pool, so the pool runs them in turn with the rest.
#[test]
fn queues_no_more_than_two_rounds_of_loads_on_the_pool_ahead_of_other_work() {
  let workers: RenderWorkers = RenderWorkers::new(Arc::new(create_test_pool(2)));
  let bound: u32 = workers.get_width() as u32 * 2;
  let (open, gate): (Sender<()>, Receiver<()>) = channel();
  let gate: Arc<Mutex<Receiver<()>>> = Arc::new(Mutex::new(gate));
  let (started, starts): (Sender<()>, Receiver<()>) = channel();
  let ran: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));

  for _ in 0..bound * 4 {
    let (gate, started, ran) = (Arc::clone(&gate), started.clone(), Arc::clone(&ran));

    workers.submit(LoadPriority::Normal, move || {
      let _ = started.send(());
      let _ = gate.lock().unwrap_or_else(PoisonError::into_inner).recv_timeout(WAIT);
      ran.fetch_add(1, Ordering::AcqRel);
    });
  }

  // Every worker holds a load, the gate shut.
  for _ in 0..workers.get_width() {
    starts.recv_timeout(WAIT).expect("a load starts");
  }

  let (seen, ran_before): (Sender<u32>, Receiver<u32>) = channel();
  let counter: Arc<AtomicU32> = Arc::clone(&ran);

  workers.get_pool().spawn(move || {
    let _ = seen.send(counter.load(Ordering::Acquire));
  });
  drop(open);

  let before: u32 = ran_before.recv_timeout(WAIT).expect("the other work runs");

  assert!(before <= bound, "{before} loads ran first");
}

#[test]
fn runs_every_load_submitted() {
  let workers: RenderWorkers = RenderWorkers::new(Arc::new(create_test_pool(2)));
  let (told, heard): (Sender<u32>, Receiver<u32>) = channel();

  for load in 0..50 {
    let told: Sender<u32> = told.clone();

    workers.submit(LoadPriority::Normal, move || {
      let _ = told.send(load);
    });
  }

  let mut ran: Vec<u32> = (0..50)
    .map(|_| heard.recv_timeout(WAIT).expect("a load runs"))
    .collect();

  ran.sort_unstable();

  assert_eq!(ran, (0..50).collect::<Vec<u32>>());
}
