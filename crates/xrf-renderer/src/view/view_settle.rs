/// Progress of a view through the cuts numbered by its camera's host (`CameraJumps::declared`): the latest cut seen,
/// and the latest one drawn settled.
///
/// A cut empties every history and makes every cache due. It is settled by the first submitted frame that drew every
/// cache whole (`ShadowCulls::is_whole`), with every history warmed up (`ViewFeature::count_warm_up_frames`), from a
/// scene that could settle when the frame was prepared (`LevelScene::is_settleable`). That frame shows nothing of the
/// previous place and no unsettled noise.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(crate) struct ViewSettle {
  declared: u64,
  /// Whether the scene could settle when this frame was prepared.
  is_scene_settleable: bool,
  drawn: u64,
}

impl ViewSettle {
  /// Records the latest cut numbered by this frame's camera host.
  pub(crate) fn see(&mut self, declared: u64) {
    self.declared = declared;
  }

  /// Records whether the scene could settle when this frame was prepared.
  pub(crate) fn set_scene_settleable(&mut self, is_settleable: bool) {
    self.is_scene_settleable = is_settleable;
  }

  /// Settles the latest seen cut if the submitted frame drew every cache whole (`is_whole`), its histories owe no
  /// frames (`warm_up_frames`), and its scene could settle.
  pub(crate) fn land(&mut self, is_whole: bool, warm_up_frames: u32) {
    if is_whole && warm_up_frames == 0 && self.is_scene_settleable {
      self.drawn = self.declared;
    }
  }

  /// Returns whether the latest cut seen is settled.
  pub(crate) fn is_caught_up(&self) -> bool {
    self.drawn == self.declared
  }

  /// Returns the number of the latest settled cut, or 0 before any.
  pub(crate) fn get_drawn(&self) -> u64 {
    self.drawn
  }
}
