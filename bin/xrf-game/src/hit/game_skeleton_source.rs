use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_body::SkeletonSource;
use xrf_visual::AnimatedSkeleton;
use xrf_world::WorldLevelSource;

/// Creatures' skeletons as the played level's source reads a skinned visual's model and motion libraries, each library
/// parsed once for every visual naming it.
pub(crate) struct GameSkeletonSource {
  pub(crate) source: Arc<dyn WorldLevelSource>,
}

impl SkeletonSource for GameSkeletonSource {
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>> {
    self.source.read_animations(visual)
  }
}
