use xrf_math::glam::Vec4;

use crate::scene::static_scene::draw::slot::static_slot_info::StaticSlotInfo;
use crate::scene::static_scene::draw::static_sight_sphere::StaticSightSphere;
use crate::scene::static_scene::geometry::static_spans::StaticSpans;
use crate::scene::static_scene::item::static_sorted_run::StaticSortedRun;
use crate::scene::static_scene::static_depth_range::StaticDepthRange;
use crate::scene::static_scene::trace::static_trace_geometry::StaticTraceGeometry;
use crate::scene::static_scene::trace::static_trace_group::StaticTraceGroup;

/// Sector in the scene: the ranges it holds, and the CPU data that resolves its picks.
#[derive(Debug)]
pub(crate) struct StaticSectorProxy {
  /// World sphere around all it draws.
  pub sphere: Vec4,
  /// Lowest and highest height of all it draws, tighter than the sphere, which is as high as the sector is wide.
  pub heights: StaticDepthRange,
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
}
