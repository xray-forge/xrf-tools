use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderFrameHitch, RenderGroupCost};

use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_summary::FrameSummary;
use crate::frame::timing::hitch::hitch_detector::HitchDetector;
use crate::frame::timing::presented_frame::PresentedFrame;

/// Statistics of a viewport's frames since its last report.
#[derive(Clone, Debug)]
pub(crate) struct FrameStatistics {
  since: Instant,
  /// Whether the picture was covered in every frame counted.
  is_covered: bool,
  frames: u32,
  intervals: Vec<f32>,
  interval_sum: f32,
  interval_max: f32,
  /// Kept from one report to the next, since it compares each frame with the ones before.
  hitch_detector: HitchDetector,
  hitches: Vec<RenderFrameHitch>,
  cpu_sum: f32,
  cpu_times: Vec<f32>,
  /// GPU milliseconds of each frame read back, which arrive a few frames late.
  gpu_times: Vec<f32>,
  /// Render latency of each frame read back whose GPU clock could be calibrated to the CPU's.
  render_latencies: Vec<f32>,
  phase_sums: FramePhases,
  /// Summed record and finish milliseconds of each encode group, in the order first seen.
  group_sums: Vec<(&'static str, f32, f32)>,
}

impl FrameStatistics {
  /// Interval between a viewport's frame cost reports.
  pub(crate) const REPORT_INTERVAL: Duration = Duration::from_millis(250);

  pub(crate) fn new(now: Instant) -> Self {
    Self {
      since: now,
      is_covered: false,
      frames: 0,
      intervals: Vec::new(),
      interval_sum: 0.0,
      interval_max: 0.0,
      hitch_detector: HitchDetector::default(),
      hitches: Vec::new(),
      cpu_sum: 0.0,
      cpu_times: Vec::new(),
      gpu_times: Vec::new(),
      render_latencies: Vec::new(),
      phase_sums: FramePhases::default(),
      group_sums: Vec::new(),
    }
  }

  /// Starts over at `now` when the picture gets covered or shown, so no report mixes the two.
  pub(crate) fn follow_cover(&mut self, is_covered: bool, now: Instant) {
    if is_covered != self.is_covered {
      *self = Self {
        is_covered,
        ..Self::new(now)
      };
    }
  }

  /// Records `frame`, presented an `interval` after the previous one, with the GPU times read back with it.
  pub(crate) fn record(&mut self, interval: Duration, frame: &PresentedFrame<'_>) {
    self.hitch_detector.record(interval, frame, &mut self.hitches);

    let interval: f32 = interval.as_secs_f32() * 1000.0;
    let cpu: f32 = frame.cpu.as_secs_f32() * 1000.0;

    self.frames += 1;
    self.intervals.push(interval);
    self.interval_sum += interval;
    self.interval_max = self.interval_max.max(interval);
    self.cpu_sum += cpu;
    self.cpu_times.push(cpu);
    self.gpu_times.extend(frame.spans.iter().map(|span| span.gpu));
    self
      .render_latencies
      .extend(frame.spans.iter().filter_map(|span| span.render_latency));

    self.phase_sums += frame.phases;

    for group in frame.groups {
      let (record, finish): (f32, f32) = (group.record.as_secs_f32() * 1000.0, group.finish.as_secs_f32() * 1000.0);

      match self.group_sums.iter_mut().find(|(name, ..)| *name == group.name) {
        Some((_, records, finishes)) => {
          *records += record;
          *finishes += finish;
        }
        None => self.group_sums.push((group.name, record, finish)),
      }
    }
  }

  /// Returns whether a report is due: the interval has passed and at least one frame was drawn.
  pub(crate) fn is_due(&self, now: Instant) -> bool {
    now.duration_since(self.since) >= Self::REPORT_INTERVAL && self.frames > 0
  }

  /// Returns the summary of the frames since the last one, once a report is due.
  pub(crate) fn take(&mut self, now: Instant) -> Option<FrameSummary> {
    if !self.is_due(now) {
      return None;
    }

    let elapsed: Duration = now.duration_since(self.since);

    let frames: f32 = self.frames as f32;
    let summary: FrameSummary = FrameSummary {
      frames_per_second: frames / elapsed.as_secs_f32(),
      frame_time: self.interval_sum / frames,
      frame_time_max: self.interval_max,
      frame_times: std::mem::take(&mut self.intervals),
      hitches: std::mem::take(&mut self.hitches),
      is_covered: self.is_covered,
      cpu_time: self.cpu_sum / frames,
      cpu_times: std::mem::take(&mut self.cpu_times),
      gpu_time: (!self.gpu_times.is_empty()).then(|| self.gpu_times.iter().sum::<f32>() / self.gpu_times.len() as f32),
      gpu_times: std::mem::take(&mut self.gpu_times),
      render_latency: (!self.render_latencies.is_empty())
        .then(|| self.render_latencies.iter().sum::<f32>() / self.render_latencies.len() as f32),
      phases: self.phase_sums.to_report(self.frames),
      groups: self
        .group_sums
        .iter()
        .map(|(name, record, finish)| RenderGroupCost {
          name: (*name).to_string(),
          record: record / frames,
          finish: finish / frames,
        })
        .collect(),
    };

    *self = Self {
      is_covered: self.is_covered,
      hitch_detector: std::mem::take(&mut self.hitch_detector),
      ..Self::new(now)
    };

    Some(summary)
  }
}
