use xrf_renderer_core::{GraphTexture, UniformBinding};

use crate::feature::image::present::present_uniform::PresentUniform;
use crate::frame::targets::view_target_handles::ViewTargetHandles;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// What a view's frame leaves for its window's composition: its targets as the frame's graph imported them, its
/// finished frame and the image it shows, and its present and lighting uniforms as the frame pushed them.
#[derive(Clone, Copy)]
pub(crate) struct SceneOutput {
  pub targets: ViewTargetHandles,
  /// The finished frame at the drawn size: the scene, or the target the antialiasing or the temporal resolve wrote.
  pub scene: GraphTexture,
  /// The image the window shows: the upscaled or sharpened one, or the finished frame.
  pub shown: GraphTexture,
  pub present: UniformBinding<PresentUniform>,
  pub lighting: UniformBinding<LightingUniform>,
  /// The indirect light a debug view shows, a texel of none where it is not gathered.
  pub indirect_light: GraphTexture,
  /// The reflections a debug view shows, a texel marked untraced where they are not traced.
  pub reflections: GraphTexture,
  /// How the reflections' rays ended, which a debug view shows; a texel of no ray where they are not traced.
  pub reflection_ends: GraphTexture,
  /// The bloom the present lays over the frame: the mip-chain bloom's where it draws, the engine's target otherwise.
  pub bloom: GraphTexture,
  /// The models the view's helpers mark, in their colours, a texel of none where none is marked.
  pub marks: GraphTexture,
}
