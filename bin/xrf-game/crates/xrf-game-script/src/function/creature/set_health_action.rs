use xrf_game_definition::Definition;
use xrf_game_health::Health;
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::creature_error::CreatureError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Sets the health of a living creature at once. One left with none dies in the next health step, and only `resurrect`
/// brings it back.
#[derive(Clone, Copy, Debug, Definition)]
pub struct SetHealthAction {
  /// New health, 1 being full.
  #[field(min = 0, max = 1)]
  pub health: f32,
}

impl GameAction for SetHealthAction {
  const NAME: &'static str = "set_health";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let object: u64 = subject.get_raw();

    if !api.context.objects.get_creatures().contains(subject) {
      return Err(CreatureError::NotCreature { object }.into());
    }

    if !api.context.objects.is_alive(subject) {
      return Err(CreatureError::Dead { object }.into());
    }

    let left: ObjectCreature = ObjectCreature {
      health: self.health.clamp(Health::MIN_HEALTH, Health::MAX_HEALTH),
    };

    // The engine's update, not the setter, kills a creature with no health.
    if !left.is_alive() {
      api
        .context
        .combat
        .health
        .killed
        .insert(subject, api.context.tick, api.context.tick);
    }

    api.context.objects.set_creature(subject, left);

    Ok(())
  }
}
