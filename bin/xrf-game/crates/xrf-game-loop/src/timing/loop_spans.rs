use std::time::Duration;

use crate::timing::loop_span_timed::LoopSpanTimed;

/// Span timing for one step, writing times by the span's place, or nothing without reading the clock.
///
/// The state never sees it, so a step behaves the same timed or not and replays match their recording.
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

  /// Creates spans timed into `times` by place; places past its end are not timed.
  pub fn timed(times: &'a mut [Duration]) -> Self {
    Self { times: Some(times) }
  }

  /// Times the span at `place` in the state's spans until the returned guard drops.
  pub fn time(&mut self, place: usize) -> LoopSpanTimed<'_> {
    LoopSpanTimed::start(self.times.as_deref_mut().and_then(|times| times.get_mut(place)))
  }
}
