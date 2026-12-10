use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::feature::view::view_restart::ViewRestart;

/// What every feature unit of a view answers alike: the end of a frame, submitted or not, and a restart.
pub(crate) trait ViewFeature {
  /// Ends a frame that was submitted: what it copied out for reading back is asked for, and what it wrote becomes what
  /// the next reads. Nothing for a unit reading nothing back and keeping no history.
  fn end_frame(&mut self, _end: &mut ViewFrameEnd<'_>) {}

  /// Ends a frame that was never submitted: what it copied out is dropped, and what it was noted to have drawn or kept
  /// is forgotten, so the next frame draws it again. A unit noting either must answer here; nothing for one noting
  /// none.
  fn abandon_frame(&mut self) {}

  /// Starts over what it carries between frames, as `restart` asks, before its next frame prepares. A unit carrying a
  /// clock, an easing, a noise turn or a history must answer here; nothing for one carrying none.
  fn restart(&mut self, _restart: ViewRestart) {}
}

/// A unit made only while the view needs it: while there is none, there is nothing to end or start over.
impl<T: ViewFeature> ViewFeature for Option<T> {
  fn end_frame(&mut self, end: &mut ViewFrameEnd<'_>) {
    if let Some(unit) = self {
      unit.end_frame(end);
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
}
