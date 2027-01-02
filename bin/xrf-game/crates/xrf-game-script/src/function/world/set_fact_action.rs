use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_expression::{ExpressionEntity, ExpressionFact, ExpressionScope, ExpressionType};
use xrf_game_facts::{FactDefinitions, FactKind};
use xrf_game_objects::ObjectId;

use crate::api::game_object_api::GameObjectApi;
use crate::function::action::game_action_error::GameActionError;
use crate::function::game_action::GameAction;
use crate::function::world::declared_value::DeclaredValue;

/// Sets a fact of the world, which saves keep. A value the fact does not take, or an entity that is not there, changes
/// nothing.
#[derive(Clone, Debug, Definition)]
pub struct SetFactAction {
  /// Fact to set.
  pub fact: DefinitionReference<FactKind>,
  /// New value, as the fact's definition writes its default. A boolean without one becomes true. A fact that holds an
  /// entity takes `none`, `actor` or another fact that holds one, and also a field of the event such as `subject` in a
  /// definition, or an object's id in a command.
  pub value: Option<DeclaredValue>,
}

impl SetFactAction {
  /// Returns whether the fact holds an entity by what `scope` declares.
  fn takes_entity(&self, scope: ExpressionScope<'_>) -> bool {
    matches!(
      scope.facts.find_fact(self.fact.get_name()),
      Some(ExpressionFact {
        r#type: ExpressionType::Entity,
        ..
      })
    )
  }

  /// Returns the entity its value names, if it names one.
  fn get_entity(&self) -> Option<&ExpressionEntity> {
    self.value.as_ref()?.entity.as_ref()
  }

  fn get_text(&self) -> Option<&str> {
    self.value.as_ref().map(|value| value.text.as_str())
  }
}

impl GameAction for SetFactAction {
  const NAME: &'static str = "set_fact";

  type Subject = ();

  fn find_problem(&self, scope: ExpressionScope<'_>) -> Option<String> {
    let fact: &str = self.fact.get_name();
    let problem: Option<String> = match self.get_text() {
      Some(text) if text != DeclaredValue::NONE && self.takes_entity(scope) => {
        ExpressionEntity::read(text, scope).err()
      }
      text => scope.facts.find_value_problem(fact, text),
    };

    problem.map(|problem| format!("cannot set the fact '{fact}': {problem}"))
  }

  fn list_undeclared_entities(&self, scope: ExpressionScope<'_>) -> Vec<ExpressionEntity> {
    self
      .get_entity()
      .filter(|_| self.takes_entity(scope))
      .cloned()
      .into_iter()
      .collect()
  }

  fn run(&self, api: &mut GameObjectApi<'_>, (): ()) -> Result<(), GameActionError> {
    let definitions: &FactDefinitions = api.context.fact_definitions;
    let fact: &str = self.fact.get_name();

    // A definition may have the name of an entity, so the fact tells which of the two the text is.
    match self.get_entity() {
      Some(entity) if definitions.holds_entity(fact) => {
        // The event of an item removed names what has left the game.
        let entity: ObjectId = api
          .find_entity(entity)
          .filter(|entity| api.context.objects.get_records().contains(*entity))
          .ok_or(GameActionError::EntityNotFound)?;

        api.context.facts.set_entity(definitions, fact, entity)?;
      }
      _ => api.context.facts.set(definitions, fact, self.get_text())?,
    }

    Ok(())
  }
}
