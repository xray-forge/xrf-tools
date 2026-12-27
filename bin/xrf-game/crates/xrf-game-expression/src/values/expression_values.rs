use xrf_game_objects::ObjectId;

use crate::values::expression_call::ExpressionCall;
use crate::values::expression_value::ExpressionValue;

/// Current values of what conditions read. Values of facts alone keep the default methods, as a condition over facts
/// names no entity and calls nothing.
pub trait ExpressionValues {
  /// Returns the value of the fact numbered `fact`, or `None` when it names nothing.
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>>;

  /// Returns the game's actor.
  fn get_actor(&self) -> Option<ObjectId> {
    None
  }

  /// Returns the answer of `call`, asked of `entity` when its function takes one, or `None` when it has none.
  fn call(&self, _call: &ExpressionCall, _entity: Option<ObjectId>) -> Option<ExpressionValue<'_>> {
    None
  }
}
