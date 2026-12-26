use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::span::{JobSpan, RecordedSpan};

/// Spans closed through a job's handle, from any thread.
///
/// The lock is taken once per span, which is fine for spans as coarse as a job's phases.
#[derive(Debug, Default)]
pub(crate) struct SpanRecord {
  spans: Mutex<Vec<RecordedSpan>>,
  /// Number of spans opened.
  opened: AtomicU64,
}

impl SpanRecord {
  /// Opens a span and returns its opening order, to pass to [`Self::close`].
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

  /// Takes every closed span, sorted by start and then by opening order.
  pub(crate) fn take(&self) -> Vec<JobSpan> {
    let mut spans: Vec<RecordedSpan> = std::mem::take(&mut *self.spans.lock().unwrap_or_else(PoisonError::into_inner));

    spans.sort_by_key(|recorded| (recorded.span.start, recorded.opened));
    spans.into_iter().map(|recorded| recorded.span).collect()
  }
}
