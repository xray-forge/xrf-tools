use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::ProxyHandle;

/// Spawned object for the acceleration structures: its model, place and transform.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceObject<'s> {
  pub model: ProxyHandle<RenderModel>,
  pub place: u32,
  pub transform: &'s Mat4,
}
