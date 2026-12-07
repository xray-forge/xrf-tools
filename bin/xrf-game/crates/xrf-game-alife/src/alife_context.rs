use xrf_game_objects::ObjectRegistry;
use xrf_math::glam::Vec3;

use crate::alife_config::AlifeConfig;
use crate::alife_state::AlifeState;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeHooks;

/// What an A-Life step reads and writes: the game's A-Life config, the world's A-Life state, the object registry it
/// switches, its hooks, the actor's graph level (`None` off the graph), the actor's engine-space position, and the
/// event destination.
pub struct AlifeContext<'a> {
  pub config: &'a AlifeConfig,
  pub state: &'a mut AlifeState,
  pub objects: &'a mut ObjectRegistry,
  pub hooks: &'a AlifeHooks,
  pub level: Option<u8>,
  pub actor: Vec3,
  pub events: &'a mut Vec<AlifeEvent>,
}
