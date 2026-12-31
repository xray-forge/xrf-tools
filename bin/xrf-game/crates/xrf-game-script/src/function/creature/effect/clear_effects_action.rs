use xrf_game_definition::Definition;
use xrf_game_effects::EffectRequest;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Takes every effect off a living creature online, whatever put them on.
#[derive(Clone, Copy, Debug, Definition)]
pub struct ClearEffectsAction {}

impl GameAction for ClearEffectsAction {
  const NAME: &'static str = "clear_effects";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    api.request_effect(subject, EffectRequest::RemoveAll)?;

    Ok(())
  }
}
