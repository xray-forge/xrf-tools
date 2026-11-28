//! A spawned visual is read once by its name and the motion posing it: every object asking for it shares that read and
//! what it reported, and the same visual posed by another motion is read apart.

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

        Err(XrfError::new_not_found_error("no such visual in a test"))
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
