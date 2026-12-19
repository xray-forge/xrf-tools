use xrf_collections::HashSet;
use xrf_math::glam::Mat4;
use xrf_renderer_contract::RenderModel;
use xrf_renderer_core::ProxyHandle;

use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// What of a static scene its trace is built over: the arenas its structures read, the sectors with geometry, the
/// models an object stands as, and the still and movable objects' places.
pub(super) struct TraceInputs<'s> {
  pub(super) geometry: &'s StaticGeometry,
  pub(super) sectors: Vec<(u32, &'s [StaticTraceGeometry], &'s [StaticTraceGroup])>,
  pub(super) models: Vec<(ProxyHandle<RenderModel>, &'s [StaticTraceGeometry])>,
  pub(super) objects: Vec<(ProxyHandle<RenderModel>, u32, &'s Mat4)>,
  pub(super) movable: Vec<(ProxyHandle<RenderModel>, u32, &'s Mat4)>,
}

impl<'s> TraceInputs<'s> {
  pub(super) fn list(statics: &'s StaticScene) -> Self {
    let objects: Vec<(ProxyHandle<RenderModel>, u32, &Mat4)> = statics.list_trace_objects().collect();
    let movable: Vec<(ProxyHandle<RenderModel>, u32, &Mat4)> = statics.list_traced_movable().collect();
    let standing: HashSet<ProxyHandle<RenderModel>> =
      objects.iter().chain(&movable).map(|(model, ..)| *model).collect();

    Self {
      geometry: &statics.geometry,
      sectors: statics
        .list_trace_sectors()
        .filter(|(_, sections, groups)| !sections.is_empty() || !groups.is_empty())
        .collect(),
      // Only the models an object stands as: one whose objects all left the scene takes no memory.
      models: statics
        .list_trace_models()
        .filter(|(model, _)| standing.contains(model))
        .collect(),
      objects,
      movable,
    }
  }
}
