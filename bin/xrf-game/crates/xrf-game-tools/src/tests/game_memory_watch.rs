use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::memory::game_memory_watch::GameMemoryWatch;
use crate::memory::game_process_memory::GameProcessMemory;

/// Creates process memory with `bytes` committed and no working set.
fn committed(bytes: u64) -> GameProcessMemory {
  GameProcessMemory {
    committed: bytes,
    working_set: None,
  }
}

#[test]
fn reads_the_processs_memory_at_most_once_a_second_however_often_it_is_asked() {
  let mut watch: GameMemoryWatch = GameMemoryWatch::default();
  let reads: Cell<u64> = Cell::new(0);
  let start: Instant = Instant::now();
  let read = || {
    reads.set(reads.get() + 1);

    Ok(committed(reads.get() * 1_000))
  };

  // Three seconds of builds every 33 ms, as the overlay builds.
  for build in 0..=90_u32 {
    watch.read_if_due(start + Duration::from_millis(33) * build, read);
  }

  assert_eq!(reads.get(), 3, "read at 0, 1.023 and 2.046 s");
  assert_eq!(watch.get_last(), Some(committed(3_000)));
}

#[test]
fn keeps_none_for_a_failed_read_and_the_next_due_read_again() {
  let mut watch: GameMemoryWatch = GameMemoryWatch::default();
  let start: Instant = Instant::now();

  watch.read_if_due(start, || Ok(committed(7)));
  watch.read_if_due(start + GameMemoryWatch::PERIOD, || Err(String::from("refused")));

  assert_eq!(watch.get_last(), None, "a failed read is no figure, never the last one");

  watch.read_if_due(start + GameMemoryWatch::PERIOD * 2, || Ok(committed(9)));

  assert_eq!(watch.get_last(), Some(committed(9)));
}

#[cfg(windows)]
#[test]
fn reads_what_the_running_process_has_committed_and_holds_of_it_resident() {
  let memory: GameProcessMemory = GameProcessMemory::read().expect("Windows answers for the process itself");

  assert!(memory.committed > 1024 * 1024, "{memory:?}");

  // An older Windows tells no private working set; where one is told, the pages resident are some of those committed.
  if let Some(working_set) = memory.working_set {
    assert!(working_set > 64 * 1024, "{memory:?}");
    assert!(working_set <= memory.committed, "{memory:?}");
  }
}

#[cfg(target_os = "macos")]
#[test]
fn reads_the_running_processs_footprint_which_grows_with_what_it_writes() {
  const WRITTEN: usize = 64 * 1024 * 1024;

  let before: GameProcessMemory = GameProcessMemory::read().expect("macOS answers for the process itself");
  let written: Vec<u8> = std::hint::black_box(vec![1; WRITTEN]);
  let after: GameProcessMemory = GameProcessMemory::read().expect("macOS answers for the process itself");

  assert!(before.committed > 1024 * 1024, "{before:?}");
  // Half of it, as other tests of this process free memory meanwhile.
  assert!(
    after.committed > before.committed + WRITTEN as u64 / 2,
    "{before:?}, then {after:?}"
  );
  assert_eq!(after.working_set, None);
  drop(written);
}
