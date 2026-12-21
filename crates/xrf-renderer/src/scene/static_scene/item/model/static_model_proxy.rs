use xrf_math::glam::{Vec3, Vec4};

use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_sight::StaticSight;
use crate::scene::static_scene::geometry::static_cluster_run::StaticClusterRun;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::model::static_model_skin::StaticModelSkin;
use crate::scene::static_scene::item::model::static_model_slot::StaticModelSlot;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;

/// One spawned model as the scene holds it, once whatever objects stand as it: the ranges its geometry, clusters, slots
/// and skin take, and what an object standing as it needs.
#[derive(Debug)]
pub(crate) struct StaticModelProxy {
  pub spans: StaticSpans,
  /// The slots it is cut into: a row an object stands as each.
  pub slots: Vec<StaticModelSlot>,
  /// The runs of clusters its translucent parts are cut into, in their parts' order.
  pub sorted: Vec<StaticClusterRun>,
  /// What of it drawn by passes of their own its parts bring into sight.
  pub sight: StaticSight,
  /// Each of its slots' part, and each of its clusters' slot, both counted from its own first.
  pub slot_infos: Vec<StaticSlotInfo>,
  pub cluster_slots: Vec<u32>,
  /// Its bounding sphere and its box, its least and greatest corners, in its own space.
  pub sphere: Vec4,
  pub bounds: [Vec3; 2],
  /// Its first vertex in the models' arena, which its skin's links are counted from.
  pub vertex_start: u32,
  /// Its skin, where it is skinned.
  pub skin: Option<StaticModelSkin>,
  /// Its deferred parts as the level's acceleration structures take them; none for a skinned model, whose bind pose
  /// would reflect where its bones do not stand it.
  pub trace_geometries: Vec<StaticTraceGeometry>,
}

impl StaticModelProxy {
  /// Entries of each visible list an object standing as it may need.
  pub(crate) fn count_capacities(&self) -> [u32; StaticBatch::LIST_COUNT] {
    let mut capacities: [u32; StaticBatch::LIST_COUNT] = [0; StaticBatch::LIST_COUNT];

    for slot in &self.slots {
      for list in slot.batch.list_draw_lists(slot.passes) {
        capacities[list] += slot.clusters;
      }
    }

    capacities
  }
}
