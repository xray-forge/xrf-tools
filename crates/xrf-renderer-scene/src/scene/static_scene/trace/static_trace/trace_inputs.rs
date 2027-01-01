use crate::scene::static_scene::geometry::static_geometry::StaticGeometry;
use crate::scene::static_scene::static_scene::StaticScene;
use crate::scene::static_scene::trace::static_trace_model::StaticTraceModel;
use crate::scene::static_scene::trace::static_trace_object::StaticTraceObject;
use crate::scene::static_scene::trace::static_trace_sector::StaticTraceSector;

/// Parts of a static scene its trace is built from: the geometry arenas, the traced sectors and models, and the static
/// and movable objects.
pub(super) struct TraceInputs<'s> {
  pub(super) geometry: &'s StaticGeometry,
  pub(super) sectors: Vec<StaticTraceSector<'s>>,
  pub(super) models: Vec<StaticTraceModel<'s>>,
  pub(super) objects: Vec<StaticTraceObject<'s>>,
  pub(super) movable: Vec<StaticTraceObject<'s>>,
}

impl<'s> TraceInputs<'s> {
  pub(super) fn of(statics: &'s StaticScene) -> Self {
    Self {
      geometry: &statics.geometry,
      sectors: statics
        .list_trace_sectors()
        .filter(|sector| !sector.is_empty())
        .collect(),
      // Every model in the scene, with or without objects, so a structure is built before its first object arrives.
      models: statics.list_trace_models().collect(),
      objects: statics.list_trace_objects().collect(),
      movable: statics.list_traced_movable().collect(),
    }
  }
}
