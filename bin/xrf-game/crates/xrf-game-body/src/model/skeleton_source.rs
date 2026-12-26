use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_visual::AnimatedSkeleton;

/// Source of skeletons by visual name, such as the game's file system or a fixed set in tests. The cache calls it once
/// for each visual, from any thread.
pub trait SkeletonSource: Send + Sync {
  /// Reads the skeleton of `visual` with the motions of its libraries.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual without a skeleton, or files that cannot be read.
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>>;
}
