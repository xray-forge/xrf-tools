use xrf_game_definition::Definition;
use xrf_game_health::Health;
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::creature_error::CreatureError;
use crate::function::game_action::GameAction;

/// Sets the health of a creature at once. A creature left with none dies in the next health step.
#[derive(Clone, Copy, Debug, Definition)]
pub struct SetHealthAction {
  /// New health, 1 being full.
  #[field(min = 0, max = 1)]
  pub health: f32,
}

impl GameAction for SetHealthAction {
  const NAME: &'static str = "set_health";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let was: ObjectCreature =
      api
        .context
        .objects
        .get_creatures()
        .get(subject)
        .copied()
        .ok_or(CreatureError::NotCreature {
          object: subject.get_raw(),
        })?;
    let left: ObjectCreature = ObjectCreature {
      health: self.health.clamp(Health::MIN_HEALTH, Health::MAX_HEALTH),
    };

    // The engine's update, not the setter, kills a creature with no health.
    if was.is_alive() && !left.is_alive() {
      api
        .context
        .combat
        .killed
        .insert(subject, api.context.tick, api.context.tick);
    }

    api.context.objects.set_creature(subject, left);

    Ok(())
  }
}
