use xrf_math::glam::{Vec3, Vec4};

use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_list_capacities::StaticListCapacities;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::model::static_model_slot::StaticModelSlot;
use crate::scene::static_scene::surface::static_model_surface_key::StaticModelSurfaceKey;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// Spawned model in the scene, shared by every object that uses it: its ranges and what each object needs from it.
#[derive(Debug)]
pub(crate) struct StaticModelProxy {
  pub spans: StaticSpans,
  /// Surface of each part, held until the model is removed.
  pub surfaces: Vec<StaticModelSurfaceKey>,
  /// Slots of the model; an object has one row in each.
  pub slots: Vec<StaticModelSlot>,
  /// Runs of clusters of its translucent parts, in part order.
  pub sorted: Vec<StaticClusterRun>,
  /// Parts with their own passes that it brings into sight.
  pub sight: StaticSight,
  /// Origin of each slot, and slot of each cluster, both counted from the model's first.
  pub slot_infos: Vec<StaticSlotInfo>,
  pub cluster_slots: Vec<u32>,
  /// Bounding sphere, then the box's least and greatest corners, in model space.
  pub sphere: Vec4,
  pub bounds: [Vec3; 2],
  /// First vertex in the models' arena, from which its skin links are counted.
  pub vertex_start: u32,
  /// Skin, when it is skinned.
  pub skin: Option<StaticModelSkin>,
  /// Deferred parts for the acceleration structures; none for a skinned model, which would be traced in its bind pose.
  pub trace_geometries: Vec<StaticTraceGeometry>,
}

impl StaticModelProxy {
  /// Returns the entries of each visible list that one object of this model may need.
  pub(crate) fn count_capacities(&self) -> StaticListCapacities {
    let mut capacities: StaticListCapacities = StaticListCapacities::default();

    for slot in &self.slots {
      for list in slot.batch.list_draw_lists(slot.passes) {
        capacities.put(list, slot.clusters);
      }
    }

    capacities
  }
}
