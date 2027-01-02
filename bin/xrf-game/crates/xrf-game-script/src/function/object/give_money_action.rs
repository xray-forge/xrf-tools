use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Gives money to one whose entity has an `inventory`, as creatures do. Nobody has more than 2147483647.
#[derive(Clone, Debug, Definition)]
pub struct GiveMoneyAction {
  /// Money to give.
  #[field(min = 1, max = 2147483647)]
  pub amount: u32,
}

impl GameAction for GiveMoneyAction {
  const NAME: &'static str = "give_money";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let ScriptContext { objects, inventory, .. } = &mut api.context;

    inventory.give_money(objects, subject, self.amount)?;

    Ok(())
  }
}
