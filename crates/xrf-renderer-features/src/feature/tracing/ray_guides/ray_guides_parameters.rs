use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Bindings of the ray reconstruction guides pass: the G-buffer, the wet surface and reach, the lighting, and the hit
/// distances of the reflections (in their trace's alpha) and of the indirect light.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct RayGuidesParameters {
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_surface: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_reach: GraphTexture,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  /// Reflections' trace at its own size, or an empty texel when none are traced.
  #[texture(d2, unfilterable)]
  pub traced: GraphTexture,
  /// Distance each indirect light ray went, at the size it was traced at; zero where it met nothing or none was traced.
  #[texture(d2, unfilterable)]
  pub diffuse_hits: GraphTexture,
}
