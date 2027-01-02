use xrf_game_attributes::{AttributeId, AttributeName};
use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::value::script_object_type::ScriptObjectType;

/// Sets the stored value of an attribute of a living creature online at once, such as how fed, irradiated or drunk it
/// is. The modifiers of its effects still apply.
#[derive(Clone, Debug, Definition)]
pub struct SetAttributeAction {
  /// Stored attribute, such as satiety, radiation or alcohol.
  pub attribute: AttributeName,
  /// New value, limited to the attribute's range.
  pub value: f32,
}

impl GameAction for SetAttributeAction {
  const NAME: &'static str = "set_attribute";

  type Subject = ObjectId;

  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::Creature;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    api.ensure_living(subject)?;

    let ScriptContext { effects, tick, .. } = &mut api.context;
    let attribute: AttributeId = effects.attribute_registry.resolve_stored(&self.attribute)?;

    effects
      .attributes
      .get_mut_or_default(subject, *tick)
      .set_base(attribute, self.value, effects.attribute_registry);

    Ok(())
  }
}
