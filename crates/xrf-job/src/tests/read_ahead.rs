//! Reads each value once by name, ahead on a pool when asked, never letting a read ahead decide a value.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;

use rayon::ThreadPool;

use crate::execution::ReadAhead;
use crate::testing::{TEST_WORKER_NAME, create_test_pool};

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

#[test]
fn reads_a_value_once_on_the_needing_thread_and_nothing_ahead_without_a_pool() {
  let (mut cache, reads) = counted();

  cache.read_ahead(["a"]);
  assert_eq!((cache.len(), cache.count_pending()), (0, 0));

  let value: String = cache.find_or_read("a").clone();

  cache.find_or_read("a");
  assert!(!value.contains(TEST_WORKER_NAME), "{value}");
  assert_eq!(reads.load(Ordering::SeqCst), 1);
}

#[test]
fn takes_a_read_ahead_that_ended_without_reading_again_and_tells_only_of_what_was_needed() {
  let pool: Arc<ThreadPool> = Arc::new(create_test_pool(1));
  let (cache, reads) = counted();
  let mut cache: ReadAhead<String> = cache.with_pool(Arc::clone(&pool));

  cache.read_ahead(["a", "b", "a"]);
  // One worker runs what reaches it in order: once this returns, both reads ahead answered.
  pool.install(|| ());

  assert_eq!(reads.load(Ordering::SeqCst), 2);
  assert_eq!((cache.len(), cache.count_pending()), (0, 2), "nothing needed yet");
  assert!(cache.find_or_read("a").contains(TEST_WORKER_NAME));
  assert_eq!((cache.len(), cache.count_pending()), (1, 1));
  assert_eq!(reads.load(Ordering::SeqCst), 2, "nothing read twice");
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
fn forgets_every_value_and_read_ahead_when_cleared_and_reads_each_again_when_needed() {
  let pool: Arc<ThreadPool> = Arc::new(create_test_pool(1));
  let (cache, reads) = counted();
  let mut cache: ReadAhead<String> = cache.with_pool(Arc::clone(&pool));

  cache.find_or_read("a");
  cache.read_ahead(["b"]);
  pool.install(|| ());
  cache.clear();

  assert_eq!((cache.len(), cache.count_pending()), (0, 0));
  cache.find_or_read("a");
  cache.find_or_read("b");
  assert_eq!(reads.load(Ordering::SeqCst), 4, "each read again");
}

#[test]
fn reads_through_a_read_set_anew_forgetting_what_the_read_before_gave_and_keeping_the_pool() {
  let pool: Arc<ThreadPool> = Arc::new(create_test_pool(1));
  let (cache, reads) = counted();
  let mut cache: ReadAhead<String> = cache.with_pool(Arc::clone(&pool));

  cache.find_or_read("a");
  cache.read_ahead(["b"]);
  pool.install(|| ());
  cache.set_read(|name: &str| format!("{name} anew"));

  assert_eq!((cache.len(), cache.count_pending()), (0, 0));
  assert_eq!(cache.find_or_read("a"), "a anew");

  cache.read_ahead(["b"]);
  assert_eq!(cache.count_pending(), 1, "the pool is kept");
  pool.install(|| ());
  assert_eq!(cache.find_or_read("b"), "b anew");
  assert_eq!(reads.load(Ordering::SeqCst), 2, "the read before is not asked again");
}

#[test]
fn reads_every_value_needed_first_at_once_on_the_installed_pool() {
  let (mut cache, reads) = counted();

  create_test_pool(3).install(|| cache.read_all(["a", "b", "c", "a"]));

  assert_eq!(cache.len(), 3);
  assert_eq!(reads.load(Ordering::SeqCst), 3);
  assert!(cache.values().all(|value| value.contains(TEST_WORKER_NAME)));
}
