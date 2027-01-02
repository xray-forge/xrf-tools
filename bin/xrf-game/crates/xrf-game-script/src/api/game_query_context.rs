use xrf_game_expression::{ExpressionCall, ExpressionValue, ExpressionValues};
use xrf_game_facts::FactValues;
use xrf_game_inventory::MoneyStore;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_volumes::VolumeOccupants;

use crate::function::expression::game_function_call::GameFunctionCall;
use crate::logic::state_machine::run::state_machine_values::StateMachineValues;

/// Parts of the game that conditions and value queries read. It is built from a shared game, so none of them can change
/// it or draw.
#[derive(Clone, Copy)]
pub struct GameQueryContext<'a> {
  pub objects: &'a ObjectRegistry,
  pub player: ObjectId,
  pub facts: FactValues<'a>,
  pub state_machines: StateMachineValues<'a>,
  /// Who is inside which volume.
  pub volumes: &'a VolumeOccupants,
  /// Money of every owner of an inventory.
  pub money: &'a MoneyStore,
}

impl ExpressionValues for GameQueryContext<'_> {
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>> {
    ExpressionValues::get(&self.facts, fact)
  }

  fn get_actor(&self) -> Option<ObjectId> {
    Some(self.player)
  }

  fn find_object(&self, name: &str) -> Option<ObjectId> {
    self.objects.find_by_story_id(name)
  }

  fn call(&self, call: &ExpressionCall, object: Option<ObjectId>) -> Option<ExpressionValue<'_>> {
    call.get::<GameFunctionCall>()?.answer(self, object)
  }
}
