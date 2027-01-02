use xrf_game_definition::{Definition, DefinitionFieldIssue};
use xrf_game_health::Health;
use xrf_game_objects::{ObjectCreature, ObjectId};

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_combat_context::ScriptCombatContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::combat::stop_attack_action::StopAttackAction;
use crate::function::creature::creature_error::CreatureError;
use crate::function::creature::effect::clear_effects_action::ClearEffectsAction;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Brings a dead creature back to life at once, its wounds closed, with no effect, attack or walk of before. It keeps
/// its items and attributes, such as radiation. One that is alive is left as it is.
#[derive(Clone, Copy, Debug, Definition)]
pub struct ResurrectAction {
  /// Health it comes back with, 1 being full.
  #[field(default = 1.0, above = 0, max = 1)]
  pub health: f32,
}

impl GameAction for ResurrectAction {
  const NAME: &'static str = "resurrect";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let object: u64 = subject.get_raw();
    let creature: ObjectCreature = ObjectCreature {
      health: self.health.min(Health::MAX_HEALTH),
    };

    if !api.context.objects.get_creatures().contains(subject) {
      return Err(CreatureError::NotCreature { object }.into());
    }

    if api.context.objects.is_alive(subject) {
      return Ok(());
    }

    if !creature.is_alive() {
      return Err(GameActionError::Parameters(vec![DefinitionFieldIssue {
        path: String::from("health"),
        message: String::from("must be above 0"),
      }]));
    }

    let ScriptCombatContext { health, corpses, .. } = &mut api.context.combat;

    health.wounds.remove(subject);
    corpses.remove(subject);
    api.context.objects.set_creature(subject, creature);

    // Death ends these later than a script may hear of it, and then finds the creature alive.
    api.context.navigation.stores.end(subject);

    if api.context.objects.is_online(subject) {
      StopAttackAction {}.run(api, subject)?;
      ClearEffectsAction {}.run(api, subject)?;
    }

    Ok(())
  }
}
