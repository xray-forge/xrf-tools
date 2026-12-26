use std::sync::Arc;

use crate::pack::visual::motion::visual_motion_bake::VisualMotionBake;

/// Bone transforms of one baked motion, all bones of frame 0, then of frame 1.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualMotionPose {
  pub description: VisualMotionBake,
  /// Shared, because a bake takes megabytes.
  pub transforms: Arc<[f32]>,
}
