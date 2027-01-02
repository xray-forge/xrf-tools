use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::{ExpressionFact, ExpressionRead, ExpressionScope, ExpressionType};
use xrf_game_facts::{FactDefinitions, FactKind};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::function::world::declared_value::DeclaredValue;

/// Sets a fact of the world, which saves keep. A value the fact does not take, or an object that is not there, changes
/// nothing.
#[derive(Clone, Debug, Definition)]
pub struct SetFactAction {
  /// Fact to set.
  pub fact: DefinitionReference<FactKind>,
  /// New value, as the fact's definition writes its default, or one that is read: `fact.price`, `event.killer`,
  /// `actor`. A boolean without one becomes true. A fact that holds an object also takes `none`, and an object's id in
  /// a command.
  pub value: Option<DeclaredValue>,
}

impl GameAction for SetFactAction {
  const NAME: &'static str = "set_fact";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    let fact: &str = self.fact.get_name();
    let declared: Option<ExpressionFact> = scope.facts.find_fact(fact);
    let problem: Option<String> = match (&self.value, declared) {
      (Some(value), Some(declared)) if value.read.is_some() => {
        value
          .find_problem(declared.r#type, scope)
          .or_else(|| match &value.read {
            Some(ExpressionRead::Fact(other))
              if declared.r#type == ExpressionType::Definition && !scope.facts.has_same_kind(declared.id, other.id) =>
            {
              Some(format!("'{}' names definitions of another kind", value.text))
            }
            _ => None,
          })
      }
      (
        Some(value),
        Some(ExpressionFact {
          r#type: ExpressionType::Object,
          ..
        }),
      ) if value.text != DeclaredValue::NONE => value.find_problem(ExpressionType::Object, scope),
      (value, _) => scope
        .facts
        .find_value_problem(fact, value.as_ref().map(|value| value.text.as_str())),
    };

    problem.map(|problem| format!("cannot set the fact '{fact}': {problem}"))
  }

  fn list_undeclared_reads(&self) -> Vec<ExpressionRead> {
    self.value.iter().filter_map(|value| value.read.clone()).collect()
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let definitions: &FactDefinitions = api.context.fact_definitions;
    let fact: &str = self.fact.get_name();

    match &self.value {
      Some(DeclaredValue {
        object: Some(object), ..
      }) if definitions.holds_object(fact) => {
        let object: ObjectId = api.require_object(object)?;

        api.context.facts.set_object(definitions, fact, object)?;
      }
      Some(DeclaredValue { read: Some(read), .. }) => {
        let text: String = api.find_text(read).ok_or(GameActionError::ValueNotFound)?;

        api.context.facts.set(definitions, fact, Some(&text))?;
      }
      value => api
        .context
        .facts
        .set(definitions, fact, value.as_ref().map(|value| value.text.as_str()))?,
    }

    Ok(())
  }
}
