use xrf_game_definition::{DefinitionPart, DefinitionSchema, DefinitionValue};

use crate::function::game_action::GameAction;
use crate::function::game_condition::GameCondition;
use crate::function::game_function_kind::GameFunctionKind;
use crate::function::game_value_query::GameValueQuery;

/// Function as its type declares it, without its code. Its subject is always an object.
#[derive(Clone, Copy, Debug)]
pub struct GameFunctionDeclaration {
  pub name: &'static str,
  pub kind: GameFunctionKind,
  /// Parameters after the subject, in call order, with the function's own description.
  pub parameters: &'static DefinitionSchema,
}

impl GameFunctionDeclaration {
  pub(crate) fn of_condition<F: GameCondition>() -> Self {
    Self::new::<F>(F::NAME, GameFunctionKind::Condition)
  }

  pub(crate) fn of_value<F: GameValueQuery>() -> Self {
    Self::new::<F>(F::NAME, GameFunctionKind::Value(F::Value::describe()))
  }

  pub(crate) fn of_action<F: GameAction>() -> Self {
    Self::new::<F>(F::NAME, GameFunctionKind::Action)
  }

  fn new<F: DefinitionPart>(name: &'static str, kind: GameFunctionKind) -> Self {
    Self {
      name,
      kind,
      parameters: F::describe(),
    }
  }
}
