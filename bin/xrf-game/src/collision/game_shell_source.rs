use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_collision::ShellSource;
use xrf_math::Aabb;
use xrf_visual::AnimatedSkeleton;
use xrf_world::WorldLevelSource;

/// Props' shells as the played level's source reads a visual: a boned one's skeleton, each motion library parsed once
/// for every visual naming it, and any one's header bounds.
pub(crate) struct GameShellSource {
  pub(crate) source: Arc<dyn WorldLevelSource>,
}

impl ShellSource for GameShellSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.source.read_animations(visual)
  }

  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb> {
    self.source.read_visual_bounds(visual)
  }
}
