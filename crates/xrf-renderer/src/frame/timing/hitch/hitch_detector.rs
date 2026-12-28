use std::collections::VecDeque;
use std::time::Duration;

use xrf_renderer_contract::{RenderFrameHitch, RenderFrameRate, RenderHitchCause};

use crate::frame::timing::hitch::frame_parts::FrameParts;
use crate::frame::timing::presented_frame::PresentedFrame;
use crate::frame::timing::span::frame_span::FrameSpan;

/// Slow frame whose cause waits for the GPU times of the frames before it.
#[derive(Clone, Copy, Debug)]
struct PendingHitch {
  tag: u64,
  parts: FrameParts,
}

/// Finds the frames that take clearly longer than the recent ones, and what held each.
///
/// A slow frame is reported a few frames late, once the GPU times it depends on are read back.
#[derive(Clone, Debug, Default)]
pub(crate) struct HitchDetector {
  /// Limit and vsync of the latest frames; the usual times start over when it changes.
  frame_rate: Option<RenderFrameRate>,
  /// Latest frames, oldest first.
  recent: VecDeque<FrameParts>,
  /// Latest GPU times, oldest first.
  spans: VecDeque<FrameSpan>,
  pending: VecDeque<PendingHitch>,
}

impl HitchDetector {
  /// Number of frames that the usual times are the medians of, about a second.
  const KEPT: usize = 120;
  /// Frames needed before any counts as slow.
  pub(crate) const WARM_UP: usize = 30;
  /// Share of the usual frame time that a slow frame exceeds.
  const RATIO: f32 = 1.3;
  /// Milliseconds over the usual frame time that a slow frame takes at least.
  const EXCESS: f32 = 4.0;
  /// Number of frames before a slow one whose GPU work can hold it: D3D12 waits for the second before, Vulkan for the
  /// third.
  const HOLDING_FRAMES: u64 = 3;
  /// Frames after which a slow one no longer waits for GPU times.
  pub(crate) const PATIENCE: u64 = 8;

  /// Records `frame`, presented an `interval` after the previous one, and adds the slow frames whose cause is now known
  /// to `found`.
  pub(crate) fn record(&mut self, interval: Duration, frame: &PresentedFrame<'_>, found: &mut Vec<RenderFrameHitch>) {
    let parts: FrameParts = FrameParts::of(interval, frame);

    if self.frame_rate.replace(frame.frame_rate) != Some(frame.frame_rate) {
      self.recent.clear();
      self.pending.clear();
    }

    for span in frame.spans {
      Self::keep(&mut self.spans, *span);
    }

    if self.is_slow(&parts) {
      self.pending.push_back(PendingHitch { tag: frame.tag, parts });
    }

    Self::keep(&mut self.recent, parts);

    while let Some(hitch) = self.pending.front()
      && self.is_known(hitch, frame.tag)
    {
      found.push(self.describe(hitch));
      self.pending.pop_front();
    }
  }

  fn keep<T>(kept: &mut VecDeque<T>, value: T) {
    if kept.len() == Self::KEPT {
      kept.pop_front();
    }

    kept.push_back(value);
  }

  fn is_slow(&self, parts: &FrameParts) -> bool {
    if self.recent.len() < Self::WARM_UP {
      return false;
    }

    let usual: f32 = self.get_usual(|parts| parts.interval);

    parts.interval > (usual * Self::RATIO).max(usual + Self::EXCESS)
  }

  /// Returns whether the GPU times that `hitch` depends on were read back, or are no longer waited for at frame `now`.
  fn is_known(&self, hitch: &PendingHitch, now: u64) -> bool {
    self.spans.back().is_some_and(|span| span.tag + 1 >= hitch.tag) || now >= hitch.tag + Self::PATIENCE
  }

  fn describe(&self, hitch: &PendingHitch) -> RenderFrameHitch {
    let parts: &FrameParts = &hitch.parts;
    let usual_frame_time: f32 = self.get_usual(|parts| parts.interval);
    let gpu_time: Option<f32> = self
      .spans
      .iter()
      .filter(|span| (hitch.tag.saturating_sub(Self::HOLDING_FRAMES)..hitch.tag).contains(&span.tag))
      .map(|span| span.gpu)
      .reduce(f32::max);
    let gpu_growth: f32 = gpu_time.map_or(0.0, |time| {
      time - Self::find_median(self.spans.iter().map(|span| span.gpu))
    });
    let image_growth: f32 = parts.image_wait - self.get_usual(|parts| parts.image_wait);
    let cpu_growth: f32 = parts.cpu - self.get_usual(|parts| parts.cpu);
    let other_growth: f32 = parts.get_other() - self.get_usual(FrameParts::get_other);

    // The render thread waits for a long GPU frame as it does for a late image, so the GPU is ruled out first.
    let cause: RenderHitchCause = if gpu_growth >= (parts.interval - usual_frame_time) / 2.0 {
      RenderHitchCause::Gpu
    } else if cpu_growth >= image_growth.max(other_growth) {
      RenderHitchCause::RenderThread
    } else if image_growth >= other_growth {
      RenderHitchCause::Swapchain
    } else {
      RenderHitchCause::Other
    };

    RenderFrameHitch {
      cause,
      frame_time: parts.interval,
      usual_frame_time,
      image_wait: parts.image_wait,
      cpu_time: parts.cpu,
      gpu_time,
    }
  }

  /// Returns the median of `part` over the recent frames.
  fn get_usual(&self, part: impl Fn(&FrameParts) -> f32) -> f32 {
    Self::find_median(self.recent.iter().map(part))
  }

  /// Returns the median of `times`, or 0 when there are none.
  fn find_median(times: impl Iterator<Item = f32>) -> f32 {
    let mut times: Vec<f32> = times.collect();
    let middle: usize = times.len() / 2;

    if times.is_empty() {
      0.0
    } else {
      *times.select_nth_unstable_by(middle, f32::total_cmp).1
    }
  }
}
