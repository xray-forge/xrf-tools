use xrf_renderer_core::{GraphTexture, PassParameters};

/// Bindings of the light visibility pass.
///
/// It reads the light shadow atlas, the atlas of the translucent casters and their comparison sampler, and the lights'
/// contact shadows with their threshold, at half the frame's size. It writes the visibility, one light's share per slot
/// and four slots a layer.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct LightShadowingParameters<'a> {
  #[texture(d2, depth)]
  pub shadow_atlas: GraphTexture,
  #[texture(d2, depth)]
  pub shadow_translucents: GraphTexture,
  #[sampler(comparison)]
  pub shadow_sampler: &'a wgpu::Sampler,
  #[texture(d2_array, uint)]
  pub light_contact: GraphTexture,
  #[texture(d2, unfilterable)]
  pub light_threshold: GraphTexture,
  #[storage_texture(d2_array, rgba8unorm, write)]
  pub light_visibility_out: GraphTexture,
}
