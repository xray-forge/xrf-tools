use crate::alloc::SpanWrites;

fn take(writes: &mut SpanWrites) -> Vec<(u64, Vec<u8>)> {
  let mut runs: Vec<(u64, Vec<u8>)> = Vec::new();

  writes.take_runs(|offset, bytes| runs.push((offset, bytes.to_vec())));

  runs
}

#[test]
fn coalesces_contiguous_writes_into_one_run() {
  let mut writes: SpanWrites = SpanWrites::default();

  writes.push(8, &[3, 3, 3, 3]);
  writes.push(0, &[1, 1, 1, 1]);
  writes.push(4, &[2, 2, 2, 2]);
  writes.push(32, &[9, 9, 9, 9]);

  assert_eq!(
    take(&mut writes),
    [(0, vec![1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3]), (32, vec![9, 9, 9, 9])]
  );
  assert!(writes.is_empty());
}

#[test]
fn applies_a_later_write_over_an_earlier_one() {
  let mut writes: SpanWrites = SpanWrites::default();

  writes.push(0, &[1, 1, 1, 1, 1, 1, 1, 1]);
  writes.push(4, &[2, 2, 2, 2]);
  writes.push(0, &[3, 3, 3, 3]);

  assert_eq!(take(&mut writes), [(0, vec![3, 3, 3, 3, 2, 2, 2, 2])]);
}

// As when a span is cleared and another is allocated over part of it in the same frame.
#[test]
fn applies_a_later_write_over_an_earlier_one_starting_after_it() {
  let mut writes: SpanWrites = SpanWrites::default();

  writes.push(4, &[2, 2, 2, 2]);
  writes.push(0, &[1, 1, 1, 1, 1, 1, 1, 1]);

  assert_eq!(take(&mut writes), [(0, vec![1; 8])]);

  writes.push(8, &[5, 5]);
  writes.push(2, &[0; 8]);
  writes.push(6, &[7, 7]);
  writes.push(20, &[9]);

  assert_eq!(take(&mut writes), [(2, vec![0, 0, 0, 0, 7, 7, 0, 0]), (20, vec![9])]);
}

// Records written in order, as a whole sector's are, go up from where they are held.
#[test]
fn passes_a_run_queued_in_order_without_a_copy() {
  let mut writes: SpanWrites = SpanWrites::default();
  let mut runs: Vec<(u64, Vec<u8>)> = Vec::new();
  let mut places: Vec<usize> = Vec::new();

  writes.push(40, &[1, 2]);
  writes.push(42, &[3, 4]);
  writes.push(0, &[5, 6]);
  writes.take_runs(|offset, bytes| {
    places.push(bytes.as_ptr() as usize);
    runs.push((offset, bytes.to_vec()));
  });

  assert_eq!(runs, [(0, vec![5, 6]), (40, vec![1, 2, 3, 4])]);
  assert_eq!(places[0], places[1] + 4, "both lie as they were queued");
}
