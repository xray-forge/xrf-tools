use std::time::Duration;

/// Mapping between a scene's clock and the mixer's frames.
///
/// The offset is taken from the frames the scene sends, and moves only when they drift past [`Self::DRIFT`]. A clock
/// that is stepped, paced in bursts or late by a frame therefore never makes a playing voice jump.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SceneClock {
  /// Mixer frame at which the scene's clock was zero.
  offset: Option<i64>,
}

impl SceneClock {
  /// Drift allowed between the scene's clock and the mixer's before it is anchored again.
  pub(crate) const DRIFT: Duration = Duration::from_millis(100);

  /// Follows a scene frame stamped `time` that arrives at mixer frame `frame` of `rate`, and returns whether the clock
  /// was anchored anew.
  pub(crate) fn follow(&mut self, time: Duration, frame: u64, rate: u32) -> bool {
    let anchored: i64 = frame.cast_signed() - Self::get_frames(time, rate);
    let drift: i64 = Self::get_frames(Self::DRIFT, rate);

    match self.offset {
      Some(offset) if (anchored - offset).abs() <= drift => false,
      _ => {
        self.offset = Some(anchored);
        true
      }
    }
  }

  /// Returns the scene's time at mixer frame `frame` of `rate`, or `None` before the first frame anchored it.
  pub(crate) fn get_time(&self, frame: u64, rate: u32) -> Option<Duration> {
    let offset: i64 = self.offset?;
    let frames: i64 = (frame.cast_signed() - offset).max(0);

    Some(Duration::from_secs_f64(frames as f64 / f64::from(rate.max(1))))
  }

  /// Returns the mixer frame of `rate` at the scene's `time`, or `None` before the first frame anchored it.
  pub(crate) fn get_frame(&self, time: Duration, rate: u32) -> Option<u64> {
    let offset: i64 = self.offset?;

    Some((offset + Self::get_frames(time, rate)).max(0).cast_unsigned())
  }

  fn get_frames(time: Duration, rate: u32) -> i64 {
    (time.as_secs_f64() * f64::from(rate)).round() as i64
  }
}
