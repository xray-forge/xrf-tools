use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use xrf_job::testing::create_test_pool;

use crate::{LoadNode, LoadPriority, LoadWorkers, StagingBudget, StagingReservation};

const WAIT: Duration = Duration::from_secs(10);

// Other work on the pool waits behind two rounds of loads at most, however many are queued: the dispatch hands them
// over from outside the pool, so the pool runs them in turn with the rest.
#[test]
fn queues_no_more_than_two_rounds_of_loads_on_the_pool_ahead_of_other_work() {
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(2)));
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
  let workers: LoadWorkers = LoadWorkers::new(Arc::new(create_test_pool(2)));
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

// A load that stages waits in the queue, never on the pool, while the bytes reserved staged reach the budget, and runs
// once whoever recorded the copies drops the reservation.
#[test]
fn starts_a_load_that_stages_once_the_staged_bytes_drop_back_within_budget() {
  let workers: LoadWorkers = LoadWorkers::with_staging_budget(Arc::new(create_test_pool(2)), 100);
  let budget: StagingBudget = workers.get_staging_budget();
  let (staged, reservations): (Sender<StagingReservation>, Receiver<StagingReservation>) = channel();
  let (ran, runs): (Sender<&'static str>, Receiver<&'static str>) = channel();
  let first: LoadNode<()> = workers.launch_staged(LoadPriority::Normal, "first", &[], {
    let ran: Sender<&'static str> = ran.clone();

    move || {
      let _ = staged.send(budget.reserve(100));
      let _ = ran.send("first");
    }
  });

  assert_eq!(runs.recv_timeout(WAIT), Ok("first"));

  let reservation: StagingReservation = reservations.recv_timeout(WAIT).expect("the first load staged");
  let _: LoadNode<()> = workers.launch_staged(LoadPriority::Critical, "second", &[&first], move || {
    let _ = ran.send("second");
  });

  assert!(
    runs.recv_timeout(Duration::from_millis(100)).is_err(),
    "the second load waits for the budget"
  );
  assert_eq!(reservation.get_bytes(), 100);

  drop(reservation);

  assert_eq!(runs.recv_timeout(WAIT), Ok("second"));
}
