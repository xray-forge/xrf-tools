use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::image::present::present_uniform::PresentUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::frame::targets::view_target_handles::ViewTargetHandles;

/// Outputs of a view's frame for its window's composition: its targets, images and uniforms in the frame graph.
#[derive(Clone, Copy)]
pub(crate) struct SceneOutput {
  pub targets: ViewTargetHandles,
  /// Finished frame at the drawn size: the scene, or the target written by the antialiasing or the temporal resolve.
  pub scene: GraphTexture,
  /// Image shown in the window: the upscaled or sharpened one, or the finished frame.
  pub shown: GraphTexture,
  pub present: UniformBinding<PresentUniform>,
  pub lighting: UniformBinding<LightingUniform>,
  /// Indirect light for its debug view; an empty texel when it is not gathered.
  pub indirect_light: GraphTexture,
  /// Reflections for their debug view; a texel marked untraced when they are not traced.
  pub reflections: GraphTexture,
  /// Endings of the reflections' rays for their debug view; a texel without a ray when they are not traced.
  pub reflection_ends: GraphTexture,
  /// Bloom added by the present pass: the mip-chain bloom when drawn, otherwise the engine's target.
  pub bloom: GraphTexture,
  /// Models marked by the view's helpers, in their colours; an empty texel when none is marked.
  pub marks: GraphTexture,
}
