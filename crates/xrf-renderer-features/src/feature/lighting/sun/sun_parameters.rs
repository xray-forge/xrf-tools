use xrf_renderer_core::{GraphTexture, PassParameters, UniformBinding};

use crate::feature::lighting::contact_shadows::contact_shadow_uniform::ContactShadowUniform;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;

/// Inputs of the sun's pass: the G-buffer, the material and BRDF tables, the frame's lighting, the shadow cascades, the
/// contact shadows and the traced shadow, a lit texel where it is not traced.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 1)]
pub(crate) struct SunParameters<'a> {
  #[texture(d2, unfilterable)]
  pub albedo_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub normal_target: GraphTexture,
  #[texture(d2, unfilterable)]
  pub material_target: GraphTexture,
  #[texture(d2, depth)]
  pub depth_target: GraphTexture,
  #[texture(d3, float)]
  pub material_lut: GraphTexture,
  #[texture(d2, unfilterable)]
  pub brdf_table: GraphTexture,
  #[sampler(filtering)]
  pub lut_sampler: &'a wgpu::Sampler,
  #[uniform]
  pub lighting: UniformBinding<LightingUniform>,
  #[include]
  pub sun_maps: SunShadowMapParameters,
  #[uniform]
  pub shadows: UniformBinding<ShadowUniform>,
  #[texture(d2, unfilterable)]
  pub contact_shadows: GraphTexture,
  /// Settings of the contact shadows' march, with its size and the texel of each two by two it starts from at half
  /// size.
  #[uniform]
  pub contact: UniformBinding<ContactShadowUniform>,
  #[texture(d2, unfilterable)]
  pub sun_traced: GraphTexture,
  /// Wet surface and the gloss the wet reach added, which give the surface its water film under the shared BRDF.
  #[texture(d2, unfilterable)]
  pub wet_surface: GraphTexture,
  #[texture(d2, unfilterable)]
  pub wet_reach: GraphTexture,
  /// Comparison sampler of the cascades' maps (`SunPass::get_compare`).
  #[sampler(comparison)]
  pub shadow_compare: &'a wgpu::Sampler,
}
