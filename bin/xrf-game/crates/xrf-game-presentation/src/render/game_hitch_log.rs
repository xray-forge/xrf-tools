use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderFrameHitch, RenderHitchCause};

use crate::render::game_hitch_counts::GameHitchCounts;

/// Counts the slow frames of play and words them for the log.
#[derive(Debug, Default)]
pub(crate) struct GameHitchLog {
  counts: GameHitchCounts,
  /// Whether lines are written, as in a development run.
  is_enabled: bool,
  is_background: bool,
  written_at: Option<Instant>,
  /// Slow frames left out since the last line.
  skipped: usize,
}

impl GameHitchLog {
  /// Shortest time between two lines.
  pub(crate) const INTERVAL: Duration = Duration::from_secs(1);

  pub(crate) fn get_counts(&self) -> GameHitchCounts {
    self.counts
  }

  pub(crate) fn enable(&mut self) {
    self.is_enabled = true;
  }

  /// Sets whether the game is in the background, which the lines name.
  pub(crate) fn set_background(&mut self, is_background: bool) {
    self.is_background = is_background;
  }

  /// Counts `hitches` and returns the line to log at `now` about the slowest, or `None` while a line is not due.
  pub(crate) fn record(&mut self, hitches: &[RenderFrameHitch], now: Instant) -> Option<String> {
    for hitch in hitches {
      self.counts.add(hitch.cause);
    }

    if !self.is_enabled {
      return None;
    }

    let slowest: &RenderFrameHitch = hitches
      .iter()
      .max_by(|first, second| first.frame_time.total_cmp(&second.frame_time))?;

    if self
      .written_at
      .is_some_and(|written_at| now.duration_since(written_at) < Self::INTERVAL)
    {
      self.skipped += hitches.len();

      return None;
    }

    let more: usize = std::mem::take(&mut self.skipped) + hitches.len() - 1;

    self.written_at = Some(now);

    Some(self.describe(slowest, more))
  }

  /// Describes `hitch` and the number of slow frames left out before it (`more`).
  fn describe(&self, hitch: &RenderFrameHitch, more: usize) -> String {
    let cause: &str = match hitch.cause {
      RenderHitchCause::Gpu => "the GPU",
      RenderHitchCause::RenderThread => "the render thread",
      RenderHitchCause::Swapchain => "a late screen image",
      RenderHitchCause::Other => "pacing or presenting",
    };
    let gpu: String = hitch
      .gpu_time
      .map_or_else(|| String::from("not timed"), |time| format!("{time:.1}"));

    format!(
      "Slow frame {:.1} ms (usually {:.1}), held by {cause}: image wait {:.1}, GPU {gpu}, render thread {:.1}{}{}",
      hitch.frame_time,
      hitch.usual_frame_time,
      hitch.image_wait,
      hitch.cpu_time,
      if self.is_background { "; in the background" } else { "" },
      if more > 0 {
        format!("; {more} more since the last line")
      } else {
        String::new()
      }
    )
  }
}
