use std::ops::Range;

/// Queued writes by byte offset, coalesced into contiguous runs for the upload.
#[derive(Default)]
pub struct SpanWrites {
  entries: Vec<SpanWrite>,
  data: Vec<u8>,
}

/// One queued write: its bytes in the buffer, and where they are held in `SpanWrites::data`.
struct SpanWrite {
  target: Range<u64>,
  source: Range<usize>,
}

/// Contiguous bytes of the buffer that queued writes cover, with the writes' places in the order by offset.
struct SpanRun {
  target: Range<u64>,
  writes: Range<usize>,
}

impl SpanWrites {
  pub fn is_empty(&self) -> bool {
    self.entries.is_empty()
  }

  /// Queues `bytes` for the buffer at `offset` bytes; a later write to the same bytes wins.
  pub fn push(&mut self, offset: u64, bytes: &[u8]) {
    let start: usize = self.data.len();
    let end: u64 = offset + bytes.len() as u64;

    self.data.extend_from_slice(bytes);

    match self.entries.last_mut() {
      Some(last) if last.target.end == offset => {
        last.target.end = end;
        last.source.end = self.data.len();
      }
      _ => self.entries.push(SpanWrite {
        target: offset..end,
        source: start..self.data.len(),
      }),
    }
  }

  /// Takes the writes, passing each run of contiguous bytes with its offset to `upload` in offset order; a later write
  /// to the same bytes wins.
  ///
  /// A run queued in order is passed as it is held, without a copy.
  pub fn take_runs(&mut self, mut upload: impl FnMut(u64, &[u8])) {
    let queued: Self = std::mem::take(self);
    let mut order: Vec<usize> = (0..queued.entries.len()).collect();

    order.sort_unstable_by_key(|index| queued.entries[*index].target.start);

    for SpanRun { target, writes } in queued.list_runs(&order) {
      match &order[writes] {
        [only] => upload(target.start, &queued.data[queued.entries[*only].source.clone()]),
        writes => upload(target.start, &queued.merge(&target, writes)),
      }
    }
  }

  /// Returns the runs of the writes in `order`, sorted by offset.
  fn list_runs(&self, order: &[usize]) -> Vec<SpanRun> {
    let mut runs: Vec<SpanRun> = Vec::new();

    for (at, index) in order.iter().enumerate() {
      let target: &Range<u64> = &self.entries[*index].target;

      match runs.last_mut() {
        Some(run) if target.start <= run.target.end => {
          run.target.end = run.target.end.max(target.end);
          run.writes.end = at + 1;
        }
        _ => runs.push(SpanRun {
          target: target.clone(),
          writes: at..at + 1,
        }),
      }
    }

    runs
  }

  /// Returns the bytes of a run's `target` with its `writes` applied in the order they were queued, so the later of two
  /// overlapping ones wins whichever starts first.
  fn merge(&self, target: &Range<u64>, writes: &[usize]) -> Vec<u8> {
    let mut bytes: Vec<u8> = vec![0; (target.end - target.start) as usize];
    let mut queued: Vec<usize> = writes.to_vec();

    queued.sort_unstable();

    for index in queued {
      let write: &SpanWrite = &self.entries[index];
      let at: usize = (write.target.start - target.start) as usize;

      bytes[at..at + write.source.len()].copy_from_slice(&self.data[write.source.clone()]);
    }

    bytes
  }
}
