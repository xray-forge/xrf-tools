use xrf_game_definition::DefinitionPart;
use xrf_game_expression::{ExpressionEntity, ExpressionScope};

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_requirement::GameActionRequirement;
use crate::function::declaration::game_function_subject::GameFunctionSubject;
use crate::value::script_object_type::ScriptObjectType;

/// Change made to an object or to the world, declared on the struct of its parameters, as a [`crate::GameCondition`]
/// is.
pub trait GameAction: DefinitionPart + Send + Sync + 'static {
  /// Name scripts and definitions call it by.
  const NAME: &'static str;

  type Subject: GameFunctionSubject;

  /// Type of all the objects it takes, where it is called on one. The widest one when they have no type of their own.
  const SUBJECT_TYPE: ScriptObjectType = ScriptObjectType::GameObject;

  /// Returns the reason it cannot be asked for with these parameters, by what `scope` declares, if any.
  ///
  /// Definitions and commands are checked by it before they run. Native code is not, so [`Self::run`] must refuse the
  /// same.
  fn find_problem(&self, _scope: ExpressionScope<'_>) -> Option<String> {
    None
  }

  /// Returns what it needs the definition it names to be, for checks and graphs of definitions; `None` when any
  /// declared one does.
  fn get_requirement(&self) -> Option<GameActionRequirement> {
    None
  }

  /// Returns the entities that parameters name though their declarations do not tell so, by what `scope` declares.
  /// Those of parameters that are declared as entities are known without it.
  fn list_undeclared_entities(&self, _scope: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    Vec::new()
  }

  /// Changes `subject`.
  ///
  /// # Errors
  ///
  /// Returns the reason `subject` cannot take the change, which then changes nothing.
  fn run(&self, api: &mut GameObjectApi<'_>, subject: Self::Subject) -> Result<(), GameActionError>;
}
