use xrf_game_definition::{DefinitionPart, DefinitionSchema, DefinitionValue};

use crate::function::declaration::game_function_kind::GameFunctionKind;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;
use crate::function::game_action::GameAction;
use crate::function::game_condition::GameCondition;
use crate::function::game_value_query::GameValueQuery;

/// Function as its type declares it, without its code.
#[derive(Clone, Copy, Debug)]
pub struct GameFunctionDeclaration {
  pub name: &'static str,
  pub kind: GameFunctionKind,
  /// What it is called on, its first argument.
  pub subject: GameFunctionSubjectKind,
  /// Parameters after any subject, in call order, with the function's own description.
  pub parameters: &'static DefinitionSchema,
}

impl GameFunctionDeclaration {
  pub(crate) fn of_condition<F: GameCondition>() -> Self {
    Self::new::<F, F::Subject>(F::NAME, GameFunctionKind::Condition)
  }

  pub(crate) fn of_value<F: GameValueQuery>() -> Self {
    Self::new::<F, F::Subject>(F::NAME, GameFunctionKind::Value(F::Value::describe()))
  }

  pub(crate) fn of_action<F: GameAction>() -> Self {
    Self::new::<F, F::Subject>(F::NAME, GameFunctionKind::Action)
  }

  fn new<F: DefinitionPart, S: GameFunctionSubject>(name: &'static str, kind: GameFunctionKind) -> Self {
    Self {
      name,
      kind,
      subject: S::KIND,
      parameters: F::describe(),
    }
  }
}
