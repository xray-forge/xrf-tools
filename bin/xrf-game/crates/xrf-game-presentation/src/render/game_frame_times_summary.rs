use serde::Serialize;

/// Summary of frame times, in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct GameFrameTimesSummary {
  /// Number of frames.
  pub(crate) frames: usize,
  /// Total time covered.
  #[serde(rename = "spanMs")]
  pub(crate) span: f32,
  /// Median frame time.
  #[serde(rename = "medianMs")]
  pub median: f32,
  /// 99th percentile frame time.
  #[serde(rename = "p99Ms")]
  pub p99: f32,
  /// Mean of the slowest hundredth of the frames, at least one.
  #[serde(rename = "slowestMs")]
  pub(crate) slowest: f32,
  /// Slowest frame time.
  #[serde(rename = "worstMs")]
  pub(crate) worst: f32,
}

impl GameFrameTimesSummary {
  /// Summarizes `times` in any order; `None` when empty.
  pub fn of(mut times: Vec<f32>) -> Option<Self> {
    if times.is_empty() {
      return None;
    }

    times.sort_by(f32::total_cmp);

    let frames: usize = times.len();
    let middle: usize = frames / 2;
    let slowest: &[f32] = &times[frames - frames.div_ceil(100)..];
    let median: f32 = if frames.is_multiple_of(2) {
      times[middle - 1].midpoint(times[middle])
    } else {
      times[middle]
    };

    Some(Self {
      frames,
      span: times.iter().sum(),
      median,
      p99: Self::get_percentile(&times, 99),
      slowest: slowest.iter().sum::<f32>() / slowest.len() as f32,
      worst: times[frames - 1],
    })
  }

  /// Returns the frames presented per second over the span.
  pub(crate) fn get_frames_per_second(&self) -> f32 {
    self.frames as f32 * 1000.0 / self.span
  }

  /// Returns the 1% low: the frame rate of the slowest hundredth of the frames, as NVIDIA's FrameView defines it.
  pub fn get_low_frame_rate(&self) -> f32 {
    1000.0 / self.slowest
  }

  /// Formats the summary for the console, as `312 frames over 5.0 s: median 15.9 ms, p99 31.2 ms, worst 44.0 ms (63
  /// fps, 1% low 28)`.
  pub fn describe(&self) -> String {
    format!(
      "{} frames over {:.1} s: median {:.1} ms, p99 {:.1} ms, worst {:.1} ms ({:.0} fps, 1% low {:.0})",
      self.frames,
      self.span / 1000.0,
      self.median,
      self.p99,
      self.worst,
      self.get_frames_per_second(),
      self.get_low_frame_rate()
    )
  }

  /// Returns the `percent`th percentile of `sorted` by nearest rank.
  fn get_percentile(sorted: &[f32], percent: usize) -> f32 {
    let rank: usize = (sorted.len() * percent).div_ceil(100);

    sorted[rank.clamp(1, sorted.len()) - 1]
  }
}
