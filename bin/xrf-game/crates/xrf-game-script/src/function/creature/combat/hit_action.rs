use xrf_game_contract::{DamageTypeId, DamageTypeKind, HitRequest};
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::{ExpressionEntity, ExpressionScope};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_combat_context::ScriptCombatContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::creature::creature_error::CreatureError;
use crate::function::game_action::GameAction;

/// Hits a living creature without a weapon in the next tick. The hit passes its armour, immunities, the difficulty and
/// scripts as any other does, and may wound, wear and kill.
#[derive(Clone, Debug, Definition)]
pub struct HitAction {
  /// Damage type of the hit.
  pub damage_type: DefinitionReference<DamageTypeKind>,
  /// Power of the hit.
  #[field(default = 1.0, above = 0)]
  pub power: f32,
  /// Bone it lands on, such as bip01_head; none without one.
  pub bone: Option<String>,
  /// Piercing of the hit against armour.
  #[field(default = 0.0, min = 0)]
  pub armor_piercing: f32,
  /// Object the hit counts as dealt by; the creature itself without one.
  pub attacker: Option<ExpressionEntity>,
}

impl GameAction for HitAction {
  const NAME: &'static str = "hit";

  type Subject = ObjectId;

  fn list_entities(&self, _: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    self.attacker.iter().cloned().collect()
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    api.ensure_living(subject)?;

    let ScriptCombatContext {
      health_configs, bodies, ..
    } = &api.context.combat;
    let takes_hits: bool = api
      .context
      .objects
      .get_entity(subject)
      .is_some_and(|entity| health_configs.get(entity).is_some());

    if !takes_hits {
      return Err(
        CreatureError::TakesNoHits {
          object: subject.get_raw(),
        }
        .into(),
      );
    }

    let damage_type: DamageTypeId = api.require_damage_type(&self.damage_type)?;
    let bone: Option<String> = self
      .bone
      .as_deref()
      .map(|bone| bodies.find_bone_name(subject, bone).map(String::from))
      .transpose()?;
    let owner: ObjectId = match &self.attacker {
      Some(attacker) => api.require_entity(attacker)?,
      None => subject,
    };

    api.request(subject, |requests| {
      requests.hits.push(HitRequest {
        owner,
        damage_type,
        power: self.power,
        armor_piercing: self.armor_piercing,
        bone,
      });
    })?;

    Ok(())
  }
}
