use xrf_renderer_contract::RenderPlacedLight;
use xrf_renderer_core::ProxyHandle;

/// Key of a light a view picked: one the world placed, or one lighting the view from afar, by its index in the view's
/// lighting.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LightKey {
  Placed(ProxyHandle<RenderPlacedLight>),
  Directional(usize),
}
