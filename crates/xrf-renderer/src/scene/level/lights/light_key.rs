use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

use crate::host::world::handle::render_placed_light::RenderPlacedLight;

/// Which light a view picked: one of the level's own, or one the world placed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LightKey {
  Level(ProxyHandle<LightDescription>),
  Placed(ProxyHandle<RenderPlacedLight>),
}

impl LightKey {
  /// The level light it is, which alone may cast a shadow.
  pub(crate) fn get_level(self) -> Option<ProxyHandle<LightDescription>> {
    match self {
      Self::Level(handle) => Some(handle),
      Self::Placed(_) => None,
    }
  }
}
