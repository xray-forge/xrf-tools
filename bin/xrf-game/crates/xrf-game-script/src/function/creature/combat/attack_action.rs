use xrf_game_behaviour::AttackOrder;
use xrf_game_definition::Definition;
use xrf_game_expression::{ExpressionEntity, ExpressionScope};
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_weapons::WeaponHolder;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_combat_context::ScriptCombatContext;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::creature_error::CreatureError;
use crate::function::game_action::GameAction;

/// Orders an online creature to attack another until it is told to stop: a monster with its body, and any other with
/// the firearm in its hands, or else the most expensive one it has. One that attacks the target already goes on.
#[derive(Clone, Debug, Definition)]
pub struct AttackAction {
  /// Creature to attack.
  pub target: ExpressionEntity,
}

impl GameAction for AttackAction {
  const NAME: &'static str = "attack";

  type Subject = ObjectId;

  fn list_entities(&self, _: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    vec![self.target.clone()]
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    api.ensure_online_creature(subject)?;

    let target: ObjectId = api.require_entity(&self.target)?;
    let ScriptContext {
      objects,
      combat,
      tick,
      effective_tick,
      ..
    } = &mut api.context;
    let objects: &ObjectRegistry = objects;

    if !objects.get_creatures().contains(target) {
      return Err(
        CreatureError::TargetNotCreature {
          object: target.get_raw(),
        }
        .into(),
      );
    }

    let ScriptCombatContext {
      attacks,
      monster_attacks,
      weapon_holders,
      ..
    } = combat;
    let is_monster: bool = objects
      .get_entity(subject)
      .is_some_and(|entity| monster_attacks.contains_key(entity));

    if !is_monster && !weapon_holders.contains(subject) {
      weapon_holders.insert(subject, WeaponHolder::default(), *tick);
    }

    // A new order would start its periods again, so one repeated within each would never come to attack.
    if attacks.get(subject).is_none_or(|order| order.target != target) {
      attacks.insert(subject, AttackOrder::new(target, *effective_tick), *tick);
    }

    Ok(())
  }
}
