use xrf_renderer_contract::RenderPlacedLight;
use xrf_renderer_core::ProxyHandle;
use xrf_visual::LightDescription;

/// Key of a light a view picked: the level's own, one the world placed, or one lighting the view from afar, by its
/// index in the view's lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum LightKey {
  Level(ProxyHandle<LightDescription>),
  Placed(ProxyHandle<RenderPlacedLight>),
  Directional(usize),
}
