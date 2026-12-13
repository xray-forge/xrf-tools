/// How far a view has caught up with the cuts its camera's host numbered (`CameraJumps::declared`): the latest its
/// frame draws after, and the latest a submitted frame drew every cache whole after, none owing work to a later frame
/// (`ShadowCulls::is_whole`).
///
/// A cut makes every cache due that frame, so the frame drawing it whole is the first that shows nothing of the place
/// before; a frame abandoned lands nothing, and one whose shadow culls refused a claim waits for the frame its owed
/// work draws in.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ViewSettle {
  declared: u64,
  drawn: u64,
}

impl ViewSettle {
  /// Notes the latest cut this frame's camera host numbered.
  pub(crate) fn see(&mut self, declared: u64) {
    self.declared = declared;
  }

  /// Lands a submitted frame: where it drew every cache whole (`is_whole`), the latest numbered cut it drew after is
  /// drawn.
  pub(crate) fn land(&mut self, is_whole: bool) {
    if is_whole {
      self.drawn = self.declared;
    }
  }

  /// The latest numbered cut a submitted frame drew every cache whole after; 0 before any.
  pub(crate) fn get_drawn(&self) -> u64 {
    self.drawn
  }
}
