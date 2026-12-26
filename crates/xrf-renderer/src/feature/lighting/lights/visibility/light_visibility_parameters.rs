use xrf_renderer_core::{GraphTexture, PassParameters};

/// Results of the light visibility pass: how much of each shadowed light a pixel sees, one share per slot, four slots a
/// layer.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct LightVisibilityParameters {
  #[texture(d2_array, unfilterable)]
  pub light_visibility: GraphTexture,
  /// Weight a light must reach to be among those the contact shadows marched towards, at half the frame's size.
  #[texture(d2, unfilterable)]
  pub light_threshold: GraphTexture,
}
