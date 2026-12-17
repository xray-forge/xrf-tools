use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::compile::level_compile_phase::LevelCompilePhase;
use crate::ray::ray_trace_device::RayTraceDevice;

/// A compiled `level.ai`, where its identity came from, what traced its covers where rays were, and the compile's
/// phases in order.
#[derive(Clone, Debug, PartialEq)]
pub struct AiMapCompilation {
  pub map: AiMap,
  pub guid: AiMapGuid,
  pub traced_on: Option<RayTraceDevice>,
  pub phases: Vec<LevelCompilePhase>,
}
