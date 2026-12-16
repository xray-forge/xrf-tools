use xrf_renderer_contract::RenderPlacedLight;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

/// Which light a view picked: one of the level's own, one the world placed, or one lighting the view from afar, by its
/// place in the view's lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightKey {
  Level(ProxyHandle<LightDescription>),
  Placed(ProxyHandle<RenderPlacedLight>),
  Directional(usize),
}

impl LightKey {
  /// The level light it is, which alone may cast a shadow.
  pub(crate) fn get_level(self) -> Option<ProxyHandle<LightDescription>> {
    match self {
      Self::Level(handle) => Some(handle),
      Self::Placed(_) | Self::Directional(_) => None,
    }
  }
}
