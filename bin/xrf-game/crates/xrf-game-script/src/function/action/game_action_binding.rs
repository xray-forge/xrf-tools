use xrf_game_definition::DefinitionReader;
use xrf_game_expression::ExpressionEntity;
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::game_action::GameAction;
use crate::function::world::emit_event_action::EmitEventAction;

/// Action with the parameters of one call, run on an entity; `false` when the change is not made.
pub(crate) type BoundAction = dyn Fn(&mut GameObjectApi<'_>, Option<ObjectId>) -> bool + Send + Sync;

/// Way a definition calls an action.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GameActionBinding {
  /// Reads the action's parameters at the reader's part; `None` when they do not read, which the reader reports.
  pub(crate) read: fn(&mut DefinitionReader<'_>) -> Option<ReadAction>,
}

/// Action read from a definition.
pub(crate) struct ReadAction {
  pub(crate) run: Box<BoundAction>,
  /// Name of the state machine it starts, if it starts one.
  pub(crate) started: Option<String>,
  /// Entities its parameters name.
  pub(crate) entities: Vec<ExpressionEntity>,
  /// Event it emits, if it emits one.
  pub(crate) emitted: Option<EmitEventAction>,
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
