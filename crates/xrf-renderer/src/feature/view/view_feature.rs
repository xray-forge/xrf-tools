use crate::feature::view::view_restart::ViewRestart;

/// Frame lifecycle every feature unit of a view implements.
pub(crate) trait ViewFeature {
  /// Ends a submitted frame: requests the readback of what it copied out, and makes what it wrote the next frame's
  /// history. Does nothing by default.
  fn end_frame(&mut self) {}

  /// Ends a frame that was never submitted: drops its copied readbacks and forgets what it noted as drawn or kept, so
  /// the next frame draws it again.
  ///
  /// A unit that reads back or notes either must implement this; it does nothing by default.
  fn abandon_frame(&mut self) {}

  /// Resets the state carried between frames, as `restart` asks, before the next frame prepares.
  ///
  /// A unit with a clock, an easing, a noise turn or a history must implement this; it does nothing by default.
  fn restart(&mut self, _restart: ViewRestart) {}

  /// Returns the frames still needed after this one, before it ends, until the unit's history is settled.
  ///
  /// A history emptied by a cut, a restart or a resize needs the frames its accumulation weighs, less those drawn
  /// since. A unit that is noisy until its history averages must implement this. Zero stands for no history, one that
  /// only smooths a frame already fit to show, or one this frame did not write.
  fn count_warm_up_frames(&self) -> u32 {
    0
  }
}

/// A unit that exists only while the view needs it; `None` has nothing to end or reset.
impl<T: ViewFeature> ViewFeature for Option<T> {
  fn end_frame(&mut self) {
    if let Some(unit) = self {
      unit.end_frame();
    }
  }

  fn abandon_frame(&mut self) {
    if let Some(unit) = self {
      unit.abandon_frame();
    }
  }

  fn restart(&mut self, restart: ViewRestart) {
    if let Some(unit) = self {
      unit.restart(restart);
    }
  }

  fn count_warm_up_frames(&self) -> u32 {
    self.as_ref().map_or(0, ViewFeature::count_warm_up_frames)
  }
}
