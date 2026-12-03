use xrf_engine_target::XrayEngine;

use crate::host::zone::world_zone::WorldZone;

/// A level's zones that slow while the camera stands far, in the spawn's order, as `engine` slows them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldLevelZones {
  pub engine: XrayEngine,
  pub zones: Vec<WorldZone>,
}
