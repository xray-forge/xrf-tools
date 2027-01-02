use serde::{Deserialize, Serialize};
use xrf_collections::BTreeMap;
use xrf_game_definition::DefinitionFields;
use xrf_game_expression::{ExpressionObject, ExpressionScope};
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
  /// Object it is done to; `None` for an action about the world. Every object is named by its raw id, or as
  /// `actor`, `fact.guide` or `object.zat_guide`, and never by a field of an event.
  pub object: Option<String>,
  /// Parameters by name, each written as in a definition. One left out has its default.
  pub parameters: BTreeMap<String, String>,
}

impl GameActionCommand {
  /// Creates the call of `action` on no object, without parameters.
  pub fn new(action: &str) -> Self {
    Self {
      action: String::from(action),
      object: None,
      parameters: BTreeMap::new(),
    }
  }

  /// Sets the object it is done to, as [`Self::object`] names one.
  #[must_use]
  pub fn with_object(mut self, object: impl ToString) -> Self {
    self.object = Some(object.to_string());

    self
  }

  /// Sets the parameter `name` to `text`.
  #[must_use]
  pub fn with_parameter(mut self, name: &str, text: impl Into<String>) -> Self {
    self.parameters.insert(String::from(name), text.into());

    self
  }

  /// Runs the action for the object it names, as a rule runs it for its subject.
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

    let mut parameters: DefinitionFields = DefinitionFields::default();

    for (name, text) in &self.parameters {
      parameters.set(name, text);
    }

    let definitions: &FactDefinitions = api.context.fact_definitions;
    let scope: ExpressionScope<'_> = ExpressionScope {
      events: Some(api.context.logic.event_definitions),
      objects: Some(api.context.objects),
      ..ExpressionScope::of_facts(definitions)
    };
    let object: Option<ExpressionObject> = self
      .object
      .as_deref()
      .map(|object| ExpressionObject::read(object, scope))
      .transpose()
      .map_err(GameActionError::Object)?;
    let object: Option<ObjectId> = object
      .map(|object| api.find_object(&object).ok_or(GameActionError::ObjectNotFound))
      .transpose()?;
    let run: Box<BoundAction> =
      (binding.bind)(&parameters, definitions.get_definition_names(), scope).map_err(GameActionError::Parameters)?;

    api.enter(object.unwrap_or(api.context.player));

    run(api, object)
  }
}
