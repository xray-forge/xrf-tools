use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionFields;
use xrf_game_expression::ExpressionScope;
use xrf_game_facts::FactDefinitions;
use xrf_game_objects::ObjectId;
use xrf_text::EditDistance;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::bound_action::BoundAction;
use crate::function::action::game_action_error::GameActionError;
use crate::function::action::game_action_name::GameActionName;
use crate::function::declaration::game_function_subject_kind::GameFunctionSubjectKind;

/// Call of an action from outside a tick, as the console sends it and a recording keeps it.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GameActionCommand {
  /// Name of the action.
  pub action: String,
  /// Raw id of the object it is done to; `None` for an action about the world.
  pub object: Option<u64>,
  /// Parameters by name, each written as in a definition. One left out has its default. An entity is an object's
  /// raw id, `actor` or a fact that holds one, and never a role.
  pub parameters: BTreeMap<String, String>,
}

impl GameActionCommand {
  /// Creates the call of `action` on the object of raw id `object`, without parameters.
  pub fn new(action: &str, object: Option<u64>) -> Self {
    Self {
      action: String::from(action),
      object,
      parameters: BTreeMap::new(),
    }
  }

  /// Sets the parameter `name` to `text`.
  #[must_use]
  pub fn with_parameter(mut self, name: &str, text: impl Into<String>) -> Self {
    self.parameters.insert(String::from(name), text.into());

    self
  }

  /// Runs the action for the object of its id, as a rule runs it for its subject.
  ///
  /// # Errors
  ///
  /// Returns an error for an unknown action or object, parameters that do not read, and what the action itself refuses.
  pub(crate) fn run(&self, api: &mut GameObjectApi<'_>) -> Result<(), GameActionError> {
    let (subject, binding) = GameActionName::find(&self.action)
      .and_then(|GameActionName(function)| Some((function.subject, function.action?)))
      .ok_or_else(|| GameActionError::ActionNotFound {
        action: self.action.clone(),
        closest: EditDistance::find_closest(&self.action, GameActionName::list().iter().map(|action| action.name)),
      })?;

    if self.object.is_some() && subject == GameFunctionSubjectKind::None {
      return Err(GameActionError::UnexpectedObject);
    }

    let object: Option<ObjectId> = self.object.map(|object| Self::find_object(api, object)).transpose()?;
    let mut parameters: DefinitionFields = DefinitionFields::default();

    for (name, text) in &self.parameters {
      parameters.set(name, text);
    }

    let definitions: &FactDefinitions = api.context.fact_definitions;
    let scope: ExpressionScope<'_> = ExpressionScope {
      objects: Some(api.context.objects),
      ..ExpressionScope::of_facts(definitions)
    };
    let run: Box<BoundAction> =
      (binding.bind)(&parameters, definitions.get_definition_names(), scope).map_err(GameActionError::Parameters)?;

    api.enter(object.unwrap_or(api.context.player));

    run(api, object)
  }

  fn find_object(api: &GameObjectApi<'_>, object: u64) -> Result<ObjectId, GameActionError> {
    ObjectId::of_raw(object)
      .filter(|id| api.context.objects.get_records().contains(*id))
      .ok_or(GameActionError::ObjectNotFound { object })
  }
}
