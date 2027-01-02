use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_inventory::{LoadoutChoice, LoadoutKind};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Gives the items and the money of a loadout at once to one whose entity has an `inventory`, as creatures do.
#[derive(Clone, Debug, Definition)]
pub struct GiveLoadoutAction {
  /// Loadout to give.
  pub loadout: DefinitionReference<LoadoutKind>,
  /// Whether every item it holds goes first, but for quest items. Otherwise the items come beside them. The money
  /// always adds to what it has.
  #[field(default = false)]
  pub is_replacing: bool,
}

impl GameAction for GiveLoadoutAction {
  const NAME: &'static str = "give_loadout";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let ScriptContext {
      objects,
      random,
      inventory,
      ..
    } = &mut api.context;

    inventory.give_loadout(
      objects,
      subject,
      &LoadoutChoice::Named(String::from(self.loadout.get_name())),
      self.is_replacing,
      random,
    )?;

    Ok(())
  }
}
