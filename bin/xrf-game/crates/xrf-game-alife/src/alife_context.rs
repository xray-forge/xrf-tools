use xrf_game_graph::LevelId;
use xrf_game_objects::ObjectRegistry;
use xrf_math::glam::Vec3;

use crate::alife_state::AlifeState;
use crate::events::alife_event::AlifeEvent;
use crate::hooks::alife_hooks::AlifeHooks;
use crate::settings::alife_settings::AlifeSettings;

/// Input and output of an A-Life step.
///
/// `level` is the actor's graph level, `None` off the graph, and `actor` its position in engine space.
pub struct AlifeContext<'a> {
  pub settings: &'a AlifeSettings,
  pub state: &'a mut AlifeState,
  pub objects: &'a mut ObjectRegistry,
  pub hooks: &'a AlifeHooks,
  pub level: Option<LevelId>,
  pub actor: Vec3,
  pub events: &'a mut Vec<AlifeEvent>,
}
