use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::ProxyHandle;

/// A spawned object as the level's acceleration structures stand it: the model it stands as, its place and its
/// transform.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceObject<'s> {
  pub model: ProxyHandle<RenderModel>,
  pub place: u32,
  pub transform: &'s Mat4,
}
