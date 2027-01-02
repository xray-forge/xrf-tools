use xrf_game_behaviour::AttackController;
use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Ends the attack of an online creature, which lets go of the trigger and keeps what it holds. One that attacks nobody
/// is left as it is.
#[derive(Clone, Copy, Debug, Definition)]
pub struct StopAttackAction {}

impl GameAction for StopAttackAction {
  const NAME: &'static str = "stop_attack";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    api.ensure_online_creature(subject)?;

    let ScriptContext {
      combat, requests, tick, ..
    } = &mut api.context;

    if combat.attacks.remove(subject).is_some() {
      AttackController::release_trigger(subject, requests, *tick);
    }

    Ok(())
  }
}
