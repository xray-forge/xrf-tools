use xrf_game_contract::EffectKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_effects::{EffectId, EffectRequest};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Takes an effect off a living creature online with all its stacks, whatever put it on. An effect that is not on
/// changes nothing.
#[derive(Clone, Debug, Definition)]
pub struct RemoveEffectAction {
  /// Effect to take off.
  pub effect: DefinitionReference<EffectKind>,
}

impl GameAction for RemoveEffectAction {
  const NAME: &'static str = "remove_effect";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let effect: EffectId = api.require_effect(&self.effect)?;

    api.request_effect(subject, EffectRequest::Remove { effect })?;

    Ok(())
  }
}
