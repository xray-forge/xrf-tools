use xrf_definition::DefinitionNames;
use xrf_game_definition::{DefinitionFieldIssue, DefinitionFields, DefinitionReader};
use xrf_game_expression::ExpressionScope;

use crate::function::action::bound_action::BoundAction;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::read_action::ReadAction;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::game_action::GameAction;

/// Reader of an action's parameters from fields, which may name the definitions given and what is in the scope.
type BindAction =
  fn(&DefinitionFields, &DefinitionNames, ExpressionScope<'_>) -> Result<Box<BoundAction>, Vec<DefinitionFieldIssue>>;

/// Ways a definition and a command call an action.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameActionBinding {
  /// Reads the action's parameters at the reader's part; `None` when they do not read, which the reader reports.
  pub(crate) read: fn(&mut DefinitionReader<'_>) -> Option<ReadAction>,
  /// Reads the parameters of a command into the action.
  pub(crate) bind: BindAction,
}

impl GameActionBinding {
  pub(crate) fn of<F: GameAction>() -> Self {
    Self {
      read: Self::read::<F>,
      bind: Self::bind::<F>,
    }
  }

  fn read<F: GameAction>(reader: &mut DefinitionReader<'_>) -> Option<ReadAction> {
    let action: F = F::read(reader)?;

    if let Some(problem) = reader.get_scope().and_then(|scope| action.find_problem(scope)) {
      reader.push_part_failure(problem);

      return None;
    }

    Some(ReadAction {
      parameters: reader.list_fields().into_declared::<F>(),
      entry: action.get_entry(),
      entities: reader
        .get_scope()
        .map(|scope| action.list_entities(scope))
        .unwrap_or_default(),
      emitted: action.get_emitted().cloned(),
      run: Self::bind_action(action),
    })
  }

  fn bind<F: GameAction>(
    parameters: &DefinitionFields,
    names: &DefinitionNames,
    scope: ExpressionScope<'_>,
  ) -> Result<Box<BoundAction>, Vec<DefinitionFieldIssue>> {
    let action: F = parameters.read_in(names, scope)?;

    match action.find_problem(scope) {
      Some(message) => Err(vec![DefinitionFieldIssue {
        path: String::new(),
        message,
      }]),
      None => Ok(Self::bind_action(action)),
    }
  }

  fn bind_action<F: GameAction>(action: F) -> Box<BoundAction> {
    Box::new(move |api, object| {
      let subject: F::Subject = F::Subject::from_entity(object).ok_or(GameActionError::MissingObject)?;

      action.run(api, subject)
    })
  }
}
