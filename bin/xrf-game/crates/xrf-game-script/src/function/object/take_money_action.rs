use xrf_game_definition::Definition;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::api::script_context::ScriptContext;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;

/// Takes money from one whose entity has an `inventory`. Nothing is taken from one that has less, and the actions after
/// this one still run: have the condition ask for `money` first.
#[derive(Clone, Debug, Definition)]
pub struct TakeMoneyAction {
  /// Money to take.
  #[field(min = 1, max = 2147483647)]
  pub amount: u32,
}

impl GameAction for TakeMoneyAction {
  const NAME: &'static str = "take_money";

  type Subject = ObjectId;

  fn run(&self, api: &mut GameObjectApi<'_>, subject: ObjectId) -> Result<(), GameActionError> {
    let ScriptContext { objects, inventory, .. } = &mut api.context;

    inventory.take_money(objects, subject, self.amount)?;

    Ok(())
  }
}
