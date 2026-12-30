use std::sync::Arc;

use xrf_math::Aabb;

use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;
use crate::scene::texture::streaming::texture_streaming_bounds::TextureStreamingBounds;

/// Sector in the scene: the ranges it holds, and the CPU data that resolves its picks.
#[derive(Debug)]
pub(crate) struct StaticSectorProxy {
  /// World box around all it draws, `None` where it draws nothing. Tighter than a sphere, which is as high as the
  /// sector is wide.
  pub bounds: Option<Aabb>,
  /// Index in the level.
  pub sector: u32,
  pub spans: StaticSpans,
  /// Origin of each slot, and slot of each cluster, both counted from the sector's first.
  pub slot_infos: Vec<StaticSlotInfo>,
  pub cluster_slots: Vec<u32>,
  /// Shader table entry of each impostor, counted from the sector's first.
  pub impostor_shaders: Vec<u16>,
  /// Deferred baked sections and instanced meshes for the acceleration structures.
  pub trace_geometries: Vec<StaticTraceGeometry>,
  pub trace_groups: Vec<StaticTraceGroup>,
  /// Strictly sorted translucent runs, which a view draws back to front.
  pub sorted_runs: Vec<StaticSortedRun>,
  /// World bounding spheres of its section clusters and own-pass meshes, with the parts each brings into sight.
  pub sights: Vec<StaticSightSphere>,
  /// Bounds by which the streamer finds how near its textures are seen, shared with its loader thread.
  pub streaming_bounds: Arc<[TextureStreamingBounds]>,
}
