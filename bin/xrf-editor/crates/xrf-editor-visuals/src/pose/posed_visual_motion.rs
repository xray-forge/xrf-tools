use std::sync::Arc;

use xrf_editor_core::session::SessionId;
use xrf_visual::{VisualMotionPose, VisualRestPose, VisualTransform};

/// Motion baked for an open model, under a session of the viewer that plays it.
///
/// Playback is view state, so it is kept apart from the model and closes with the viewer or its tool.
pub struct PosedVisualMotion {
  /// Session of the model the motion was baked for.
  pub model: SessionId,
  /// Baked pose, shared by every draw of the model that plays it.
  pub pose: Arc<VisualMotionPose>,
}

impl PosedVisualMotion {
  /// Returns the pose of the bones `names`, in the model's order, at one `frame`; `None` for a frame the motion lacks.
  pub fn stand_at(&self, names: Vec<String>, frame: u32) -> Option<VisualRestPose> {
    let floats: usize = names.len() * VisualTransform::FLOATS;
    let transforms: &[f32] = self.pose.transforms.chunks_exact(floats.max(1)).nth(frame as usize)?;

    VisualRestPose::of_floats(names, transforms)
  }
}
