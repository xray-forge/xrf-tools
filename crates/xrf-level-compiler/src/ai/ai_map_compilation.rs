use crate::ai::ai_map::AiMap;
use crate::ai::ai_map_guid::AiMapGuid;
use crate::ray::ray_trace_device::RayTraceDevice;

/// Compiled `level.ai` with the origin of its identity and the device that traced its covers, if any were traced.
#[derive(Clone, Debug, PartialEq)]
pub struct AiMapCompilation {
  pub map: AiMap,
  pub guid: AiMapGuid,
  pub traced_on: Option<RayTraceDevice>,
}
