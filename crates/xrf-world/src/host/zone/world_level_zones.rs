use xrf_engine_target::XrayEngine;

use crate::host::zone::world_zone::WorldZone;

/// Zones of a level that slow down far from the camera, in the spawn's order and by the rules of `engine`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldLevelZones {
  pub engine: XrayEngine,
  pub zones: Vec<WorldZone>,
}
