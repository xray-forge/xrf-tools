use crate::feature::view::view_frame_end::ViewFrameEnd;
use crate::feature::view::view_restart::ViewRestart;

/// What every feature unit of a view answers alike: the end of a frame, and a restart.
pub(crate) trait ViewFeature {
  /// Ends a frame that was submitted: what it copied out for reading back is asked for, and what it wrote becomes what
  /// the next reads. Nothing for a unit reading nothing back and keeping no history.
  fn end_frame(&mut self, _end: &mut ViewFrameEnd<'_>) {}

  /// Starts over what it carries between frames, as `restart` asks, before its next frame prepares. A unit carrying a
  /// clock, an easing, a noise turn or a history must answer here; nothing for one carrying none.
  fn restart(&mut self, _restart: ViewRestart) {}
}
