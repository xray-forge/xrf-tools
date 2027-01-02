use xrf_game_objects::ObjectId;

use crate::values::expression_call::ExpressionCall;
use crate::values::expression_value::ExpressionValue;

/// Current values of what conditions read. Values of facts alone keep the default methods, as a condition over facts
/// names no object and calls nothing.
pub trait ExpressionValues {
  /// Returns the value of the fact numbered `fact`, or `None` when it names nothing.
  fn get(&self, fact: u32) -> Option<ExpressionValue<'_>>;

  /// Returns the game's actor.
  fn get_actor(&self) -> Option<ObjectId> {
    None
  }

  /// Returns the object that has `name` in the world.
  fn find_object(&self, _name: &str) -> Option<ObjectId> {
    None
  }

  /// Returns the answer of `call`, asked of `object` when its function takes one, or `None` when it has none.
  fn call(&self, _call: &ExpressionCall, _object: Option<ObjectId>) -> Option<ExpressionValue<'_>> {
    None
  }
}
