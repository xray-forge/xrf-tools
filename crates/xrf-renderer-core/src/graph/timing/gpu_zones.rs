use xrf_profiler::{GpuTimeline, GpuZone};

use crate::graph::timing::pass_span::PassSpan;

/// The graph's timed passes on the capture's GPU timeline, one zone a pass a frame, from the stamps the timer reads back;
/// nothing unless the build streams to Tracy.
#[derive(Default)]
pub(crate) struct GpuZones {
  timeline: GpuTimeline,
}

impl GpuZones {
  /// Sends one frame's passes' spans, in ticks of `period` nanoseconds.
  pub(super) fn send(&mut self, spans: &[PassSpan<'_>], period: f32) {
    if !xrf_profiler::IS_ENABLED {
      return;
    }

    let Some(first) = spans.first() else {
      return;
    };
    let zones = spans.iter().map(|span| GpuZone {
      name: span.pass.to_name(),
      begin: span.begin,
      end: span.end,
    });

    self.timeline.send(first.begin, period, zones);
  }
}
