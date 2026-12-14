use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_body::SkeletonSource;
use xrf_game_collision::ShellSource;
use xrf_math::Aabb;
use xrf_visual::AnimatedSkeleton;
use xrf_world::WorldLevelSource;

/// Visuals as the played level's source reads them, for creatures' bodies and props' shells alike: a boned visual's
/// skeleton with its model and motion libraries, each library parsed once for every visual naming it, and any visual's
/// header bounds.
pub(crate) struct GameVisualSource {
  pub(crate) source: Arc<dyn WorldLevelSource>,
}

impl SkeletonSource for GameVisualSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.source.read_animations(visual)
  }
}

impl ShellSource for GameVisualSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.source.read_animations(visual)
  }

  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    self.source.read_visual_bounds(visual)
  }
}
