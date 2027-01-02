use xrf_game_contract::EntityKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_objects::{EntityName, ObjectId};

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::game_action::GameAction;

/// Creates an item at once in the inventory of one whose entity has an `inventory`, as creatures do. It is placed as a
/// taken item is. An ammo box is full.
#[derive(Clone, Debug, Definition)]
pub struct GiveItemAction {
  /// Entity of the item.
  pub item: DefinitionReference<EntityKind>,
}

impl GameAction for GiveItemAction {
  const NAME: &'static str = "give_item";

  type Subject = ObjectId;

  fn get_requirement(&self) -> Option<GameActionRequirement> {
    Some(GameActionRequirement::Item(EntityName::new(self.item.get_name())))
  }

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let ScriptContext { objects, inventory, .. } = &mut api.context;

    inventory.give(objects, subject, &EntityName::new(self.item.get_name()))?;

    Ok(())
  }
}
