use std::sync::OnceLock;

use xrf_visual::LightDescription;

use crate::host::object::world_object_light::WorldObjectLight;

/// Light asked for once, and what it lights with in its object's space once the workers have read it.
pub(crate) struct ObjectLightRead {
  pub light: WorldObjectLight,
  pub described: OnceLock<Vec<LightDescription>>,
}
