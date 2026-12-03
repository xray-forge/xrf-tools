use std::time::Duration;

use crate::timing::loop_span::LoopSpan;
use crate::timing::loop_span_timed::LoopSpanTimed;

/// Span timing for a step: into per-index times on the loop thread, or into nothing, without reading the clock,
/// elsewhere. The stepper times each system through it and the state never sees it, so steps behave the same timed or
/// not and replays match their recording.
#[derive(Debug)]
pub struct LoopSpans<'a> {
  /// Time per span; `None` when untimed.
  times: Option<&'a mut [Duration]>,
}

impl<'a> LoopSpans<'a> {
  /// Creates untimed spans that never read the clock.
  pub fn untimed() -> Self {
    Self { times: None }
  }

  /// Creates spans timed into `times` by index; spans past the end are untimed.
  pub fn timed(times: &'a mut [Duration]) -> Self {
    Self { times: Some(times) }
  }

  /// Times `span` until the returned guard drops.
  pub fn time(&mut self, span: LoopSpan) -> LoopSpanTimed<'_> {
    LoopSpanTimed::start(
      self
        .times
        .as_deref_mut()
        .and_then(|times| times.get_mut(span.get_index())),
    )
  }
}
