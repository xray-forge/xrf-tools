use xrf_game_contract::EffectKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_effects::{EffectId, EffectRequest, EffectSource};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Puts an effect on a living creature online, as an item that names the effect does, by the effect's own stacking.
#[derive(Clone, Debug, Definition)]
pub struct ApplyEffectAction {
  /// Effect to put on.
  pub effect: DefinitionReference<EffectKind>,
}

impl GameAction for ApplyEffectAction {
  const NAME: &'static str = "apply_effect";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let effect: EffectId = api.require_effect(&self.effect)?;

    api.request_effect(
      subject,
      EffectRequest::Apply {
        effect,
        source: EffectSource::Action,
      },
    )?;

    Ok(())
  }
}
