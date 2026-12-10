//! Spawned visuals are read once per name and motion and shared with their report; another motion reads separately.

use std::sync::atomic::{AtomicU32, Ordering};

use xrf_error::XrfError;

use crate::visuals::SpawnVisuals;
use crate::visuals::spawn_visual_key::SpawnVisualKey;

fn key(name: &str, motion: &str) -> SpawnVisualKey {
  SpawnVisualKey {
    name: String::from(name),
    motion: String::from(motion),
  }
}

#[test]
fn reads_a_visual_once_a_motion_however_many_ask_and_apart_for_another_motion() {
  let visuals: SpawnVisuals = SpawnVisuals::new();
  let reads: AtomicU32 = AtomicU32::new(0);
  // A read that fails, as one whose cycle is missing reports itself: the report runs with the read, so once.
  let ask = |motion: &str| {
    visuals
      .get_or_read(key("monsters\\dog\\dog_red", motion), || {
        reads.fetch_add(1, Ordering::SeqCst);

        Err(XrfError::not_found("no such visual in a test"))
      })
      .is_err()
  };

  for _ in 0..5 {
    assert!(ask("stand_idle_0"));
  }

  assert_eq!(reads.load(Ordering::SeqCst), 1, "five dogs of one class share one read");

  assert!(ask("idle"));

  assert_eq!(
    reads.load(Ordering::SeqCst),
    2,
    "posed by its own idle, the visual is another read"
  );
}

#[test]
fn a_detached_cache_keeps_the_visuals_read_and_none_its_source_reads_later() {
  let visuals: SpawnVisuals = SpawnVisuals::new();
  let reads: AtomicU32 = AtomicU32::new(0);
  let ask = |visuals: &SpawnVisuals, name: &str| {
    let answer = visuals.get_or_read(key(name, "idle"), || {
      reads.fetch_add(1, Ordering::SeqCst);

      Err(XrfError::not_found("no such visual in a test"))
    });

    assert!(answer.is_err());
  };

  ask(&visuals, "before");

  let detached: SpawnVisuals = visuals.to_detached();

  ask(&visuals, "after");
  ask(&detached, "before");

  assert_eq!(reads.load(Ordering::SeqCst), 2, "a visual read before is kept");

  ask(&detached, "after");

  assert_eq!(
    reads.load(Ordering::SeqCst),
    3,
    "one its source read later is read again"
  );
}
