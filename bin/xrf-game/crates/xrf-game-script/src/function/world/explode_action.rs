use xrf_game_ballistics::Explosion;
use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::ExpressionObject;
use xrf_game_objects::EntityName;
use xrf_math::glam::Vec3;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_combat_context::ScriptCombatContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;

/// Sets off the explosion of a grenade, barrel or gas tank in the next tick. Its blast hurts and throws the creatures
/// in reach, and its fragments fly as bullets.
#[derive(Clone, Debug, Definition)]
pub struct ExplodeAction {
  /// Entity whose explosion it is.
  pub explosive: DefinitionReference<EntityKind>,
  /// Place it goes off at, in engine space.
  #[field(unit = "metres")]
  pub position: Vec3,
  /// Object its hits count as dealt by; the player without one.
  pub attacker: Option<ExpressionObject>,
}

impl GameAction for ExplodeAction {
  const NAME: &'static str = "explode";

  type Subject = ();

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Explosive(EntityName::new(
      self.explosive.get_name(),
    )))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let explosion: Explosion = Explosion {
      entity: EntityName::new(self.explosive.get_name()),
      position: self.position,
      owner: match &self.attacker {
        Some(attacker) => api.require_object(attacker)?,
        None => api.context.player,
      },
    };
    let ScriptCombatContext {
      explosion_definitions,
      explosions,
      ..
    } = &mut api.context.combat;

    explosion_definitions.ensure_explodes(&explosion)?;
    explosions.push(explosion);

    Ok(())
  }
}
