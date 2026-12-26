use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_math::Aabb;
use xrf_visual::AnimatedSkeleton;

/// Source of visuals' shells by name: the game's file system, or a fixed set in tests. Called once per visual, from any
/// thread.
pub trait ShellSource: Send + Sync {
  /// Reads the skeleton of `visual`, whose bone shapes make its shell.
  ///
  /// # Errors
  ///
  /// Returns an error for a rigid visual, which has no skeleton, or files that cannot be read.
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>>;

  /// Reads the box the file of `visual` declares, in engine-space model terms, used as a rigid visual's shell.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or read.
  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb>;
}
