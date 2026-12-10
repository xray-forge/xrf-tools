use std::sync::{Arc, Mutex};

use xrf_vfs::XrayVfs;

use crate::session_carried_parts::SessionCarriedParts;
use crate::session_part::SessionPart;
use crate::session_parts::SessionParts;

/// A part filled a key at a time after its build.
struct KeyedPart;

impl SessionPart for KeyedPart {
  type Value = Arc<Mutex<Vec<&'static str>>>;

  const NAME: &'static str = "keyed";

  const IS_POOLED: bool = false;

  fn to_detached(value: &Self::Value) -> Self::Value {
    Arc::new(Mutex::new(value.lock().unwrap().clone()))
  }
}

/// A part whole once built.
struct WholePart;

impl SessionPart for WholePart {
  type Value = Arc<u32>;

  const NAME: &'static str = "whole";
}

#[test]
fn a_carried_part_keeps_what_was_read_and_nothing_its_old_readers_add() {
  let parts: SessionParts = SessionParts::new();
  let keys: Arc<Mutex<Vec<&'static str>>> = parts.get_or_init::<KeyedPart>(Arc::default);
  let whole: Arc<u32> = parts.get_or_init::<WholePart>(|| Arc::new(1));

  keys.lock().unwrap().push("before");

  let SessionCarriedParts { parts: next, stale } = parts.to_current(&XrayVfs::new());

  // A reader still on the old snapshot reads on into its part.
  keys.lock().unwrap().push("after");

  let carried: Arc<Mutex<Vec<&'static str>>> = next.get::<KeyedPart>().expect("the part is carried");

  assert!(stale.is_empty());
  assert_eq!(*carried.lock().unwrap(), ["before"]);
  assert!(
    Arc::ptr_eq(&whole, &next.get::<WholePart>().expect("the part is carried")),
    "a part whole once built is shared"
  );
}
