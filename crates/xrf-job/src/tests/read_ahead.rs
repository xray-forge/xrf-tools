//! Reads each value once by name, ahead on a pool when asked, never letting a read ahead decide a value.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use crate::execution::ReadAhead;
use crate::testing::{TEST_WORKER_NAME, create_test_pool};

/// Upper bound for a wait on the pool, so a broken read ahead fails rather than hangs.
const WAIT: Duration = Duration::from_secs(10);

/// A read naming the thread it ran on, counting every call.
fn counted() -> (ReadAhead<String>, Arc<AtomicUsize>) {
  let reads: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
  let counter: Arc<AtomicUsize> = Arc::clone(&reads);
  let cache: ReadAhead<String> = ReadAhead::new(move |name: &str| {
    counter.fetch_add(1, Ordering::SeqCst);

    format!("{name} on {}", thread::current().name().unwrap_or_default())
  });

  (cache, reads)
}

/// Waits until `reads` reaches `count`.
fn wait_for(reads: &AtomicUsize, count: usize) {
  let deadline: Instant = Instant::now() + WAIT;

  while reads.load(Ordering::SeqCst) < count {
    assert!(Instant::now() < deadline, "the read ahead never ran");
    thread::sleep(Duration::from_millis(1));
  }
}

#[test]
fn reads_a_value_once_on_the_needing_thread_and_nothing_ahead_without_a_pool() {
  let (mut cache, reads) = counted();

  cache.read_ahead(["a"]);
  assert_eq!(cache.count_pending(), 0);
  assert_eq!(cache.get("a"), None);

  let value: String = cache.find_or_read("a").clone();

  cache.find_or_read("a");
  assert!(!value.contains(TEST_WORKER_NAME), "{value}");
  assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[test]
fn takes_a_read_ahead_that_ended_without_reading_again() {
  let (cache, reads) = counted();
  let mut cache: ReadAhead<String> = cache.with_pool(Arc::new(create_test_pool(2)));

  cache.read_ahead(["a", "b", "a"]);
  assert_eq!(cache.count_pending(), 2);
  wait_for(&reads, 2);

  // Each answer is sent as its read returns, a moment after the count: ask again until both are taken.
  let deadline: Instant = Instant::now() + WAIT;

  while cache.len() < 2 {
    assert!(Instant::now() < deadline, "the reads ahead never answered");
    cache.read_ahead([]);
    thread::sleep(Duration::from_millis(1));
  }

  assert!(cache.find_or_read("a").contains(TEST_WORKER_NAME));
  assert_eq!(reads.load(Ordering::SeqCst), 2, "nothing read twice");
  assert_eq!(cache.count_pending(), 0);
}

#[test]
fn reads_again_at_once_a_value_needed_before_its_read_ahead_ends() {
  let gate: Arc<Barrier> = Arc::new(Barrier::new(2));
  let held: Arc<Barrier> = Arc::clone(&gate);
  let mut cache: ReadAhead<String> = ReadAhead::new(move |name: &str| {
    // The worker's read waits for the test to let it go; the needing thread's never does.
    if thread::current()
      .name()
      .is_some_and(|name| name.starts_with(TEST_WORKER_NAME))
    {
      held.wait();
    }

    String::from(name)
  })
  .with_pool(Arc::new(create_test_pool(1)));

  cache.read_ahead(["slow"]);

  assert_eq!(
    cache.find_or_read("slow"),
    "slow",
    "the same value, read on this thread"
  );
  assert_eq!(cache.count_pending(), 0, "the read ahead's answer is dropped");
  gate.wait();
}

#[test]
fn reads_every_value_needed_first_at_once_on_the_installed_pool() {
  let (mut cache, reads) = counted();

  create_test_pool(3).install(|| cache.read_all(["a", "b", "c", "a"]));

  assert_eq!(cache.len(), 3);
  assert_eq!(reads.load(Ordering::SeqCst), 3);
  assert!(cache.values().all(|value| value.contains(TEST_WORKER_NAME)));
}
