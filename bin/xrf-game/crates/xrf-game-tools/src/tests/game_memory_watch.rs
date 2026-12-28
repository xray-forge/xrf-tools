use std::cell::Cell;
use std::io;
use std::time::{Duration, Instant};

use xrf_process::ProcessMemory;

use crate::memory::game_memory_watch::GameMemoryWatch;

fn committed(bytes: u64) -> ProcessMemory {
  ProcessMemory {
    committed: bytes,
    ..ProcessMemory::default()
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

  // Three seconds of builds, 33 ms apart.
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
  watch.read_if_due(start + GameMemoryWatch::PERIOD, || Err(io::Error::other("refused")));

  assert_eq!(watch.get_last(), None, "a failed read is no figure, never the last one");

  watch.read_if_due(start + GameMemoryWatch::PERIOD * 2, || Ok(committed(9)));

  assert_eq!(watch.get_last(), Some(committed(9)));
}
