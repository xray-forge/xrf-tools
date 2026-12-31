use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_inventory::{InventoryMut, LoadoutChoice, LoadoutKind};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Gives a creature the items of a loadout at once.
#[derive(Clone, Debug, Definition)]
pub struct GiveLoadoutAction {
  /// Loadout to give.
  pub loadout: DefinitionReference<LoadoutKind>,
  /// Whether everything the creature holds goes first, but for quest items. Otherwise the items come beside it.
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
      inventory_config,
      inventory_stores,
      items,
      tick,
      ..
    } = &mut api.context;

    InventoryMut {
      config: inventory_config,
      items,
      stores: inventory_stores,
      tick: *tick,
    }
    .give_loadout(
      objects,
      subject,
      &LoadoutChoice::Named(String::from(self.loadout.get_name())),
      self.is_replacing,
      random,
    )?;

    Ok(())
  }
}
