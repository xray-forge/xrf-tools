use serde::Serialize;
use xray_level::LevelAiGraphStats;
use xrf_report::Report;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::geometry::level::geometry_level_stats::GeometryLevelStats;
use crate::light::bake::light_bake_stats::LightBakeStats;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Compiler that ran a step, with its statistics and the device that traced its rays.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelCompileStepRun {
  /// Detail lighter (`DetailLighter`), with its slot counts.
  DetailLighter {
    slots: DetailSlotCounts,
    traced_on: RayTraceDevice,
  },
  /// Geometry compiler (`GeometryLevel`).
  GeometryCompiler { stats: GeometryLevelStats },
  /// Light baker (`LightBaker`), run within the geometry compile.
  LightBaker {
    stats: LightBakeStats,
    traced_on: RayTraceDevice,
  },
  /// AI map compiler (`AiMapCompiler`), with the origin of the map's identity and the graph check of the written map.
  AiMapCompiler {
    covers: AiMapCovers,
    traced_on: Option<RayTraceDevice>,
    guid: AiMapGuid,
    stats: LevelAiGraphStats,
    graph: Report,
  },
}

impl LevelCompileStepRun {
  /// Returns the device that traced the step's rays, or `None` when it traced none.
  pub fn get_traced_on(&self) -> Option<&RayTraceDevice> {
    match self {
      Self::DetailLighter { traced_on, .. } | Self::LightBaker { traced_on, .. } => Some(traced_on),
      Self::AiMapCompiler { traced_on, .. } => traced_on.as_ref(),
      Self::GeometryCompiler { .. } => None,
    }
  }
}
