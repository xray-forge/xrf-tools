use xrf_game_definition::{DefinitionPart, DefinitionSchema, DefinitionValue};
use xrf_game_expression::ExpressionType;

use crate::function::action::game_action_binding::GameActionBinding;
use crate::function::declaration::game_function_kind::GameFunctionKind;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;
use crate::function::declaration::game_function_value::GameFunctionValue;
use crate::function::expression::game_function_binding::GameFunctionBinding;
use crate::function::expression::game_function_call::GameFunctionCall;
use crate::function::game_action::GameAction;
use crate::function::game_condition::GameCondition;
use crate::function::game_value_query::GameValueQuery;
use crate::value::script_object_type::ScriptObjectType;

/// Function as its type declares it.
#[derive(Clone, Copy, Debug)]
pub struct GameFunctionDeclaration {
  pub name: &'static str,
  pub kind: GameFunctionKind,
  /// Subject it is called on, its first argument.
  pub subject: GameFunctionSubjectKind,
  /// Type of the subject it is for.
  pub subject_type: ScriptObjectType,
  /// Parameters after any subject, in call order, with the function's own description.
  pub parameters: &'static DefinitionSchema,
  /// Way a condition calls it; `None` when no condition can.
  pub(crate) binding: Option<GameFunctionBinding>,
  /// Way a definition calls it; `None` for a function that is no action.
  pub(crate) action: Option<GameActionBinding>,
}

impl GameFunctionDeclaration {
  pub(crate) fn of_condition<F: GameCondition>() -> Self {
    Self {
      binding: Some(GameFunctionBinding {
        r#type: ExpressionType::Boolean,
        bind: |arguments, names, scope| Ok(GameFunctionCall::of_condition(arguments.read::<F>(names, Some(scope))?)),
      }),
      ..Self::new::<F, F::Subject>(F::NAME, GameFunctionKind::Condition, F::SUBJECT_TYPE)
    }
  }

  pub(crate) fn of_value<F: GameValueQuery>() -> Self {
    Self {
      binding: F::Value::EXPRESSION_TYPE.map(|r#type| GameFunctionBinding {
        r#type,
        bind: |arguments, names, scope| Ok(GameFunctionCall::of_value(arguments.read::<F>(names, Some(scope))?)),
      }),
      ..Self::new::<F, F::Subject>(
        F::NAME,
        GameFunctionKind::Value {
          r#type: F::Value::describe(),
          is_optional: F::IS_OPTIONAL,
        },
        F::SUBJECT_TYPE,
      )
    }
  }

  pub(crate) fn of_action<F: GameAction>() -> Self {
    Self {
      action: Some(GameActionBinding::of::<F>()),
      ..Self::new::<F, F::Subject>(F::NAME, GameFunctionKind::Action, F::SUBJECT_TYPE)
    }
  }

  fn new<F: DefinitionPart, S: GameFunctionSubject>(
    name: &'static str,
    kind: GameFunctionKind,
    subject_type: ScriptObjectType,
  ) -> Self {
    Self {
      name,
      kind,
      subject: S::KIND,
      subject_type,
      parameters: F::describe(),
      binding: None,
      action: None,
    }
  }
}
