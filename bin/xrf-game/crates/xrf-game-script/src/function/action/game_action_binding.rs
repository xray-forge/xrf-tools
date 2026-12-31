use xrf_game_definition::DefinitionReader;

use crate::function::action::read_action::ReadAction;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::game_action::GameAction;

/// Way a definition calls an action.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameActionBinding {
  /// Reads the action's parameters at the reader's part; `None` when they do not read, which the reader reports.
  pub(crate) read: fn(&mut DefinitionReader<'_>) -> Option<ReadAction>,
}

impl GameActionBinding {
  pub(crate) fn of<F: GameAction>() -> Self {
    Self { read: Self::read::<F> }
  }

  fn read<F: GameAction>(reader: &mut DefinitionReader<'_>) -> Option<ReadAction> {
    let action: F = F::read(reader)?;

    if let Some(problem) = reader.get_scope().and_then(|scope| action.find_problem(scope)) {
      reader.push_part_failure(problem);

      return None;
    }

    Some(ReadAction {
      started: action.get_started().map(String::from),
      entities: reader
        .get_scope()
        .map(|scope| action.list_entities(scope))
        .unwrap_or_default(),
      emitted: action.get_emitted().cloned(),
      run: Box::new(move |api, entity| F::Subject::from_entity(entity).is_some_and(|subject| action.run(api, subject))),
    })
  }
}
