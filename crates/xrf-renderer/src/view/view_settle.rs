/// How far a view has caught up with the cuts its camera's host numbered (`CameraJumps::declared`): the latest its
/// frame draws after, and the latest a submitted frame drew settled after: every cache whole, none owing work to a
/// later frame (`ShadowCulls::is_whole`), every history warmed up (`ViewFeature::count_warm_up_frames`), of a scene
/// that was ready as the frame was prepared.
///
/// A cut makes every cache due that frame and empties every history, so the frame drawing it whole with its histories
/// warmed up is the first that shows nothing of the place before and none of the noise its histories average away. A
/// frame abandoned lands nothing, one whose shadow culls refused a claim waits for the frame its owed work draws in,
/// one whose histories owe frames waits for the frame they settle in, and one prepared while a part of its scene was
/// still on its way waits for one prepared without.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ViewSettle {
  declared: u64,
  /// Whether its scene was ready as this frame was prepared.
  is_ready: bool,
  drawn: u64,
}

impl ViewSettle {
  /// Notes the latest cut this frame's camera host numbered.
  pub(crate) fn see(&mut self, declared: u64) {
    self.declared = declared;
  }

  /// Notes whether its scene was ready as this frame was prepared.
  pub(crate) fn set_scene_ready(&mut self, is_ready: bool) {
    self.is_ready = is_ready;
  }

  /// Lands a submitted frame: where it drew every cache whole (`is_whole`), its histories owing no frames
  /// (`warm_up_frames`), of a scene ready as it was prepared, the latest numbered cut it drew after is drawn.
  pub(crate) fn land(&mut self, is_whole: bool, warm_up_frames: u32) {
    if is_whole && warm_up_frames == 0 && self.is_ready {
      self.drawn = self.declared;
    }
  }

  /// Whether the latest cut its frame drew after is drawn settled, none newer on its way.
  pub(crate) fn is_caught_up(&self) -> bool {
    self.drawn == self.declared
  }

  /// The latest numbered cut a submitted frame drew settled after; 0 before any.
  pub(crate) fn get_drawn(&self) -> u64 {
    self.drawn
  }
}
