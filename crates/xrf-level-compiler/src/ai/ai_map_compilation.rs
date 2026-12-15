use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::compile::level_compile_phase::LevelCompilePhase;

/// A compiled `level.ai`, where its identity came from, the GPU that traced its covers, if one did, and the compile's
/// phases in order.
#[derive(Clone, Debug, PartialEq)]
pub struct AiMapCompilation {
  pub map: AiMap,
  pub guid: AiMapGuid,
  pub gpu: Option<String>,
  pub phases: Vec<LevelCompilePhase>,
}
