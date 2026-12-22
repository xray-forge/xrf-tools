use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_visual::AnimatedSkeleton;

/// Where a visual's skeleton is read from, by the visual's name: the game's file system in a game, a fixed set in
/// tests. Asked once a visual, from any thread.
pub trait SkeletonSource: Send + Sync {
  /// The skeleton of `visual` with the motions its libraries hold.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual without a skeleton, or files that cannot be read.
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>>;
}
