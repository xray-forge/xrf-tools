use xrf_game_definition::DefinitionPart;
use xrf_game_expression::{ExpressionEntity, ExpressionScope};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::function::world::emit_event_action::EmitEventAction;
use crate::logic::state_machine::declared::state_machine_entry::StateMachineEntry;

/// Change made to an object or to the world, declared on the struct of its parameters, as a [`crate::GameCondition`]
/// is.
pub trait GameAction: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Returns the reason it cannot be asked for with these parameters, by what `scope` declares, if any.
  ///
  /// Definitions and commands are checked by it before they run. Native code is not, so [`Self::run`] must refuse the
  /// same.
  fn find_problem(&self, _scope: ExpressionScope<'_>) -> Option<String> {
    None
  }

  /// Returns the state machine it has enter a state, for checks and graphs; `None` for an action that moves none.
  fn get_entry(&self) -> Option<StateMachineEntry> {
    None
  }

  /// Returns the entities its parameters name in `scope`, for checks of the roles they play.
  fn list_entities(&self, _scope: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    Vec::new()
  }

  /// Returns the event it emits, for checks; `None` for an action that emits none.
  fn get_emitted(&self) -> Option<&EmitEventAction> {
    None
  }

  /// Changes `subject`.
  ///
  /// # Errors
  ///
  /// Returns the reason `subject` cannot take the change, which then changes nothing.
  fn run(&self, api: &mut GameObjectApi<'_>, subject: Self::Subject) -> Result<(), GameActionError>;
}
