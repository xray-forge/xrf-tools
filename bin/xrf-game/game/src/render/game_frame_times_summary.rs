use serde::Serialize;

/// What a run of frame times comes to, in milliseconds: how many frames over how long, the middle one, the one 99 in a
/// hundred are no slower than, and the slowest.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub(crate) struct GameFrameTimesSummary {
  /// How many frames.
  pub frames: usize,
  /// The milliseconds the frames cover, summed.
  #[serde(rename = "spanMs")]
  pub span: f32,
  /// The middle frame's time.
  #[serde(rename = "medianMs")]
  pub median: f32,
  /// The time 99 frames in a hundred are no slower than.
  #[serde(rename = "p99Ms")]
  pub p99: f32,
  /// The slowest frame's time.
  #[serde(rename = "worstMs")]
  pub worst: f32,
}

impl GameFrameTimesSummary {
  /// The summary of `times`, in any order; none for none.
  pub(crate) fn of(mut times: Vec<f32>) -> Option<Self> {
    if times.is_empty() {
      return None;
    }

    times.sort_by(f32::total_cmp);

    let frames: usize = times.len();
    let middle: usize = frames / 2;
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
      worst: times[frames - 1],
    })
  }

  /// The frames presented a second over the span.
  pub(crate) fn get_frames_per_second(&self) -> f32 {
    self.frames as f32 * 1000.0 / self.span
  }

  /// The summary as the console says it, as `312 frames over 5.0 s: median 15.9 ms, p99 31.2 ms, worst 44.0 ms (63
  /// fps)`.
  pub(crate) fn describe(&self) -> String {
    format!(
      "{} frames over {:.1} s: median {:.1} ms, p99 {:.1} ms, worst {:.1} ms ({:.0} fps)",
      self.frames,
      self.span / 1000.0,
      self.median,
      self.p99,
      self.worst,
      self.get_frames_per_second()
    )
  }

  /// The `percent`th percentile of `sorted` by nearest rank: the smallest time that many in a hundred are no slower
  /// than.
  fn get_percentile(sorted: &[f32], percent: usize) -> f32 {
    let rank: usize = (sorted.len() * percent).div_ceil(100);

    sorted[rank.clamp(1, sorted.len()) - 1]
  }
}
