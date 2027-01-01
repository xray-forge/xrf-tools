use std::sync::Arc;

use xrf_material_xray_import::XraySurfaceDescriptor;
use xrf_visual::{AnimatedSkeleton, VisualPackage};

/// Visual in its bind pose, packed and dressed for a picture of it alone.
pub struct BindPoseVisual {
  pub package: VisualPackage,
  /// Surface of each submesh, in order.
  pub surfaces: Vec<XraySurfaceDescriptor>,
  /// Bones without clips; `None` without a bind pose.
  pub skeleton: Option<Arc<AnimatedSkeleton>>,
}
