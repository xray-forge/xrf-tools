use xrf_profiler::{GpuTimeline, GpuZone};

use crate::graph::timing::pass_span::PassSpan;

/// GPU zones of the timed passes in a Tracy capture, one per pass per frame; does nothing in a build without Tracy.
#[derive(Default)]
pub(crate) struct GpuZones {
  timeline: GpuTimeline,
}

impl GpuZones {
  /// Sends the pass spans of one frame, in ticks of `period` nanoseconds.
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
