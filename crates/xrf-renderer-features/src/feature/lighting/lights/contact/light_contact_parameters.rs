use xrf_renderer_core::{GraphTexture, PassParameters};

/// Outputs of the light contact pass at half the frame's size.
///
/// Each slot of the contact shadows holds a light's record and the share of it kept, four slots a layer. The threshold
/// is the weight a light must reach to be among those marched, by which the visibility pass finds them.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct LightContactParameters {
  #[storage_texture(d2_array, rgba32uint, write)]
  pub light_contact_out: GraphTexture,
  #[storage_texture(d2, r32float, write)]
  pub light_threshold_out: GraphTexture,
}
