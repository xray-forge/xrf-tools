use xrf_renderer_contract::RenderPlacedLight;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

/// Key of a light a view picked: the level's own, one the world placed, or one lighting the view from afar, by its
/// index in the view's lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightKey {
  Level(ProxyHandle<LightDescription>),
  Placed(ProxyHandle<RenderPlacedLight>),
  Directional(usize),
}

impl LightKey {
  /// Returns the level light's handle; only level lights may cast shadows.
  pub(crate) fn get_level(self) -> Option<ProxyHandle<LightDescription>> {
    match self {
      Self::Level(handle) => Some(handle),
      Self::Placed(_) | Self::Directional(_) => None,
    }
  }
}
