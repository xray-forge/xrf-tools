use std::time::Duration;

use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_span_timed::LoopSpanTimed;

/// Where a step times its spans: into a time a span, by the span's index, on the loop's thread; into nothing, reading no
/// clock, for a step taken anywhere else. The state only hands it on and never reads it back, so what a step does is
/// the same timed or not, and a replay steps as its recording did.
#[derive(Debug)]
pub struct LoopSpans<'a> {
  /// A time for each of the state's spans, none where the step is not timed.
  times: Option<&'a mut [Duration]>,
}

impl<'a> LoopSpans<'a> {
  /// Spans timed into nothing: the clock is never read.
  pub fn untimed() -> Self {
    Self { times: None }
  }

  /// Spans timed into `times`, a time for each of the state's spans by its index; a span past their end is not timed.
  pub fn timed(times: &'a mut [Duration]) -> Self {
    Self { times: Some(times) }
  }

  /// Times `span` from now until what this answers is dropped.
  pub fn time(&mut self, span: LoopSpan) -> LoopSpanTimed<'_> {
    LoopSpanTimed::start(
      self
        .times
        .as_deref_mut()
        .and_then(|times| times.get_mut(span.get_index())),
    )
  }
}
