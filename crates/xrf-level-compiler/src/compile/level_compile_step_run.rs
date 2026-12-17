use serde::Serialize;
use xrf_level::LevelAiGraphStats;
use xrf_report::Report;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::geometry::level::geometry_level_stats::GeometryLevelStats;
use crate::light::bake::light_bake_stats::LightBakeStats;
use crate::ray::ray_trace_device::RayTraceDevice;

/// What ran a step of a level's compile, and what it says of the run. `traced_on` is what traced the step's rays.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelCompileStepRun {
  /// The detail lighter (`DetailLighter`) and how it met the slots.
  DetailLighter {
    slots: DetailSlotCounts,
    traced_on: RayTraceDevice,
  },
  /// The geometry compiler (`GeometryLevel`), and what it made.
  GeometryCompiler { stats: GeometryLevelStats },
  /// The light baker (`LightBaker`), run within the geometry compile, and what it made.
  LightBaker {
    stats: LightBakeStats,
    traced_on: RayTraceDevice,
  },
  /// The AI map compiler (`AiMapCompiler`): the covers it computed, where the map's identity came from, and the graph
  /// check of the map it wrote with what the map held. It traced nothing where it computed no covers.
  AiMapCompiler {
    covers: AiMapCovers,
    traced_on: Option<RayTraceDevice>,
    guid: AiMapGuid,
    stats: LevelAiGraphStats,
    graph: Report,
  },
}

impl LevelCompileStepRun {
  /// What traced the step's rays, none where it traced none.
  pub fn get_traced_on(&self) -> Option<&RayTraceDevice> {
    match self {
      Self::DetailLighter { traced_on, .. } | Self::LightBaker { traced_on, .. } => Some(traced_on),
      Self::AiMapCompiler { traced_on, .. } => traced_on.as_ref(),
      Self::GeometryCompiler { .. } => None,
    }
  }
}
