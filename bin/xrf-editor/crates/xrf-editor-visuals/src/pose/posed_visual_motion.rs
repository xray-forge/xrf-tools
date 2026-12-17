use std::sync::Arc;

use xrf_editor_core::session::SessionId;
use xrf_visual::{VisualMotionPose, VisualRestPose, VisualTransform};

/// A motion baked for an open model, held as an opening of its own by the viewer playing it: what is played is view
/// state, so it lives beside the model rather than in it, and goes with the viewer or its tool.
pub struct PosedVisualMotion {
  /// The model's opening it was baked for.
  pub model: SessionId,
  /// Shared with every draw of the model that plays it, rather than copied per draw.
  pub pose: Arc<VisualMotionPose>,
}

impl PosedVisualMotion {
  /// The bones named `names`, in the model's order, as one `frame` stands them; none for a frame the motion does not
  /// hold.
  pub fn stand_at(&self, names: Vec<String>, frame: u32) -> Option<VisualRestPose> {
    let floats: usize = names.len() * VisualTransform::FLOATS;
    let transforms: &[f32] = self.pose.transforms.chunks_exact(floats.max(1)).nth(frame as usize)?;

    VisualRestPose::of_floats(names, transforms)
  }
}
