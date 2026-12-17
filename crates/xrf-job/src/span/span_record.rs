use std::sync::{Mutex, PoisonError};

use crate::span::JobSpan;

/// The spans closed through a job's handle, from whichever thread closed them.
///
/// Locked once a span, as it closes: spans are as coarse as a job's phases, never one per unit of work.
#[derive(Debug, Default)]
pub(crate) struct SpanRecord {
  spans: Mutex<Vec<JobSpan>>,
}

impl SpanRecord {
  pub(crate) fn push(&self, span: JobSpan) {
    self.spans.lock().unwrap_or_else(PoisonError::into_inner).push(span);
  }

  /// Every span closed so far, in the order they started, leaving the record empty.
  pub(crate) fn take(&self) -> Vec<JobSpan> {
    let mut spans: Vec<JobSpan> = std::mem::take(&mut *self.spans.lock().unwrap_or_else(PoisonError::into_inner));

    spans.sort_by_key(|span| span.start);
    spans
  }
}
