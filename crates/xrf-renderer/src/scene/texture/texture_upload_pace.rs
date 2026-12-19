/// How fast loaded textures are uploaded: up to a byte budget a frame while a level loads, or as the frame's scheduler
/// grants them otherwise.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TextureUploadPace {
  Loading,
  Scheduled,
}

impl TextureUploadPace {
  /// The pace while any level `is_loading` (`LevelScene::is_loading`), else the scheduled one.
  pub(crate) fn of(is_loading: bool) -> Self {
    if is_loading { Self::Loading } else { Self::Scheduled }
  }
}
