use serde::Serialize;
use xrf_level::LevelAiGraphStats;
use xrf_report::Report;

use crate::ai::ai_map_covers::AiMapCovers;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::detail::detail_slot_counts::DetailSlotCounts;
use crate::geometry::level::geometry_level_stats::GeometryLevelStats;
use crate::light::bake::light_bake_stats::LightBakeStats;

/// What ran a step of a level's compile, and what it says of the run. A `gpu` is the GPU that traced the step's rays,
/// none where the CPU did.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum LevelCompileStepRun {
  /// The detail lighter (`DetailLighter`) and how it met the slots.
  DetailLighter {
    slots: DetailSlotCounts,
    gpu: Option<String>,
  },
  /// The geometry compiler (`GeometryLevel`), and what it made.
  GeometryCompiler { stats: GeometryLevelStats },
  /// The light baker (`LightBaker`), run within the geometry compile, and what it made.
  LightBaker { stats: LightBakeStats, gpu: Option<String> },
  /// The AI map compiler (`AiMapCompiler`): the covers it computed, where the map's identity came from, and the graph
  /// check of the map it wrote with what the map held. Its `gpu` is also none where no ray was traced.
  AiMapCompiler {
    covers: AiMapCovers,
    gpu: Option<String>,
    guid: AiMapGuid,
    stats: LevelAiGraphStats,
    graph: Report,
  },
}

impl LevelCompileStepRun {
  /// The GPU that traced the step's rays, none where the CPU did or the step traces none.
  pub fn get_gpu(&self) -> Option<&str> {
    match self {
      Self::DetailLighter { gpu, .. } | Self::LightBaker { gpu, .. } | Self::AiMapCompiler { gpu, .. } => {
        gpu.as_deref()
      }
      Self::GeometryCompiler { .. } => None,
    }
  }
}
