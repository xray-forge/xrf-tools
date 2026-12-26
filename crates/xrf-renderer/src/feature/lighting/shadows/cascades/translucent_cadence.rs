use crate::feature::lighting::shadows::shadow_sway::ShadowSway;
use crate::scene::level::level_time::LevelTime;

/// Cadence the cascades' translucent layers are drawn at: no fewer than 60 times a second.
///
/// Every frame draws them until frames come at twice that. From there a layer skips the frames it can and still keep
/// that rate, and the cascades take turns, so each frame carries a similar load.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct TranslucentCadence {
  /// Frames followed so far.
  frame: u64,
  /// Level time of the last frame.
  time: LevelTime,
  /// Smoothed seconds between frames; `None` before two frames, or with staggering off.
  interval: Option<f32>,
}

impl TranslucentCadence {
  /// Longest a layer is kept, in seconds: that of the swaying casters' other shadows, and a little more, so a 120 Hz
  /// display just short of its rate still skips every other frame.
  const KEPT_MOST: f32 = ShadowSway::INTERVAL * 1.02;
  /// Smoothing time of the frame interval, in seconds.
  const SMOOTHING: f32 = 0.5;

  /// Follows a frame at level time `time`; without `is_staggered` every layer is due on every frame.
  pub(crate) fn follow(&mut self, time: LevelTime, is_staggered: bool) {
    let elapsed: f32 = time.get_since(self.time);
    let is_first: bool = self.frame == 0;

    self.frame += 1;
    self.time = time;

    if !is_staggered {
      self.interval = None;
    } else if !is_first && elapsed > 0.0 {
      let share: f32 = 1.0 - (-elapsed / Self::SMOOTHING).exp();

      self.interval = Some(
        self
          .interval
          .map_or(elapsed, |interval| interval + (elapsed - interval) * share),
      );
    }
  }

  /// Returns whether cascade `index`'s layer, last drawn at `drawn_at`, is drawn this frame.
  ///
  /// It is on the cascade's turn, or once the layer is missing, too old, or from a later time, as after a jump back.
  pub(crate) fn is_due(&self, index: usize, drawn_at: Option<LevelTime>) -> bool {
    let is_kept: bool =
      drawn_at.is_some_and(|drawn_at| drawn_at <= self.time && self.time.get_since(drawn_at) <= Self::KEPT_MOST);

    !is_kept || (self.frame + index as u64).is_multiple_of(self.get_period())
  }

  /// Returns the frames between a cascade's turns.
  fn get_period(&self) -> u64 {
    self
      .interval
      .map_or(1, |interval| ((Self::KEPT_MOST / interval) as u64).max(1))
  }
}
