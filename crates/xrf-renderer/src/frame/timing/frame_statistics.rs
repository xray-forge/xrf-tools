use std::time::{Duration, Instant};

use xrf_renderer_core::ExecutedGroup;

use crate::contract::report::frame::render_group_cost::RenderGroupCost;
use crate::frame::timing::frame_phases::FramePhases;
use crate::frame::timing::frame_summary::FrameSummary;
use crate::frame::timing::span::frame_span::FrameSpan;

/// A viewport's frames since its last report.
#[derive(Clone, Debug)]
pub(crate) struct FrameStatistics {
  since: Instant,
  frames: u32,
  intervals: Vec<f32>,
  interval_sum: f32,
  interval_max: f32,
  cpu_sum: f32,
  cpu_times: Vec<f32>,
  /// The GPU's milliseconds on each frame read back, a few frames after it was drawn.
  gpu_times: Vec<f32>,
  /// The render latency of each frame read back whose GPU clock could be placed on the CPU's.
  render_latencies: Vec<f32>,
  phase_sums: FramePhases,
  /// Each encode group's record and finish milliseconds summed, by name in the order first seen.
  group_sums: Vec<(&'static str, f32, f32)>,
}

impl FrameStatistics {
  /// How often a viewport reports what its frames cost.
  pub(crate) const REPORT_INTERVAL: Duration = Duration::from_millis(250);

  pub(crate) fn new(now: Instant) -> Self {
    Self {
      since: now,
      frames: 0,
      intervals: Vec::new(),
      interval_sum: 0.0,
      interval_max: 0.0,
      cpu_sum: 0.0,
      cpu_times: Vec::new(),
      gpu_times: Vec::new(),
      render_latencies: Vec::new(),
      phase_sums: FramePhases::default(),
      group_sums: Vec::new(),
    }
  }

  /// Notes one presented frame: its distance from the one before, the render thread's own work on it, the GPU's time
  /// and render latency of the frame read back with it where one came back, where the render thread's time went, and
  /// what each encode group cost.
  pub(crate) fn record(
    &mut self,
    interval: Duration,
    cpu: Duration,
    span: Option<FrameSpan>,
    phases: &FramePhases,
    groups: &[ExecutedGroup],
  ) {
    let interval: f32 = interval.as_secs_f32() * 1000.0;
    let cpu: f32 = cpu.as_secs_f32() * 1000.0;

    self.frames += 1;
    self.intervals.push(interval);
    self.interval_sum += interval;
    self.interval_max = self.interval_max.max(interval);
    self.cpu_sum += cpu;
    self.cpu_times.push(cpu);
    self.gpu_times.extend(span.map(|span| span.gpu));
    self.render_latencies.extend(span.and_then(|span| span.render_latency));

    self.phase_sums += *phases;

    for group in groups {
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

  /// Whether a report is due: its interval passed since the last, and a frame was drawn.
  pub(crate) fn is_due(&self, now: Instant) -> bool {
    now.duration_since(self.since) >= Self::REPORT_INTERVAL && self.frames > 0
  }

  /// The summary of the frames since the last one taken, once a report is due.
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

    *self = Self::new(now);

    Some(summary)
  }
}
