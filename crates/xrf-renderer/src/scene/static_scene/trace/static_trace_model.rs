use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// A spawned model as the level's acceleration structures take it: its handle and its traced parts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct StaticTraceModel<'s> {
  pub model: ProxyHandle<RenderModel>,
  pub geometries: &'s [StaticTraceGeometry],
}
