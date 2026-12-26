use crate::scene::level::level_time::LevelTime;

/// The level's clock for one view's frame: `now` for animation phases, `previous` (the view's last frame) for
/// per-frame steps.
///
/// `previous` is none on the first frame and after `SceneView::restart_motion`, so every stepped unit restarts on the
/// same frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct ViewTime {
  pub now: LevelTime,
  pub previous: Option<LevelTime>,
}

impl ViewTime {
  /// Returns the seconds since the view's last frame, or `None` on a first frame. Negative when the clock ran back, as
  /// in a sequence at an earlier time.
  pub(crate) fn get_step(&self) -> Option<f64> {
    self
      .previous
      .map(|previous| self.now.get_seconds() - previous.get_seconds())
  }

  /// Returns the forward step for a per-frame sum; zero on a first frame or when the clock ran back.
  pub(crate) fn get_advance(&self) -> f64 {
    self.get_step().map_or(0.0, |step| step.max(0.0))
  }

  /// Returns the last frame's time, or this frame's on a first frame.
  pub(crate) fn get_previous(&self) -> LevelTime {
    self.previous.unwrap_or(self.now)
  }
}
