use xrf_renderer_core::{GraphTexture, PassParameters};

/// Results of the light visibility pass: how much of each shadowed light a pixel sees, one share per slot, four slots a
/// layer.
#[derive(Clone, Copy, PassParameters)]
#[parameters(group = 3)]
pub(crate) struct LightVisibilityParameters {
  #[texture(d2_array, unfilterable)]
  pub light_visibility: GraphTexture,
}
