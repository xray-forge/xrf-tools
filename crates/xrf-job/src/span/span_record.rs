use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::span::{JobSpan, RecordedSpan};

/// The spans closed through a job's handle, from whichever thread closed them.
///
/// Locked once a span, as it closes: spans are as coarse as a job's phases, never one per unit of work.
#[derive(Debug, Default)]
pub(crate) struct SpanRecord {
  spans: Mutex<Vec<RecordedSpan>>,
  /// How many spans have opened.
  opened: AtomicU64,
}

impl SpanRecord {
  /// Opens a span, answering its place among those opened, which [`Self::close`] takes.
  pub(crate) fn open(&self) -> u64 {
    self.opened.fetch_add(1, Ordering::Relaxed)
  }

  pub(crate) fn close(&self, opened: u64, span: JobSpan) {
    self
      .spans
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(RecordedSpan { opened, span });
  }

  /// Every span closed so far, in the order they started, those the clock started at once in the order they
  /// opened, leaving the record empty.
  pub(crate) fn take(&self) -> Vec<JobSpan> {
    let mut spans: Vec<RecordedSpan> = std::mem::take(&mut *self.spans.lock().unwrap_or_else(PoisonError::into_inner));

    spans.sort_by_key(|recorded| (recorded.span.start, recorded.opened));
    spans.into_iter().map(|recorded| recorded.span).collect()
  }
}
