use xrf_game_objects::ObjectRegistry;
use xrf_math::glam::Vec3;

use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeHooks;

/// Per-step A-Life input: the object registry it switches, its hooks, the actor's graph level (`None` off the graph),
/// the actor's engine-space position, and the event destination.
pub struct AlifeContext<'a> {
  pub objects: &'a mut ObjectRegistry,
  pub hooks: &'a AlifeHooks,
  pub level: Option<u8>,
  pub actor: Vec3,
  pub events: &'a mut Vec<AlifeEvent>,
}
