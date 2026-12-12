use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_math::Aabb;
use xrf_visual::AnimatedSkeleton;

/// Where a visual's shell is read from, by the visual's name: the game's file system in a game, a fixed set in tests.
/// Asked once a visual, from any thread.
pub trait ShellSource: Send + Sync {
  /// The skeleton of `visual`, whose bone shapes a kinematic visual's shell is built from.
  ///
  /// # Errors
  ///
  /// Returns an error for a rigid visual, which has no skeleton, or files that cannot be read.
  fn read_skeleton(&self, visual: &str) -> XrfResult<Arc<AnimatedSkeleton>>;

  /// The box around `visual` its file declares, in engine-space model terms, which a rigid visual's shell is.
  ///
  /// # Errors
  ///
  /// Returns an error for a visual that cannot be found or read.
  fn read_bounds(&self, visual: &str) -> XrfResult<Aabb>;
}
