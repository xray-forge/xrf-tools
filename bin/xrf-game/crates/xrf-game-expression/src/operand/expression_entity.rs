use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::values::expression_fields::ExpressionFields;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

/// Entity as a text names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpressionEntity {
  Actor,
  /// Entity that this field of what the condition or the action is for holds.
  Field(Arc<str>),
  /// Entity that the fact of this number holds.
  Fact(u32),
  /// Object of this id. A definition never names one, as an id belongs to one game.
  Object(ObjectId),
}

impl ExpressionEntity {
  const ACTOR: &'static str = "actor";

  /// Returns whether `text` always names an entity, so that no fact can have the name.
  pub(crate) fn is_word(text: &str) -> bool {
    text == Self::ACTOR
  }

  /// Returns whether it is whom or what the condition or the action is for.
  pub fn is_subject(&self) -> bool {
    matches!(self, Self::Field(field) if &**field == ExpressionField::SUBJECT)
  }

  /// Reads the entity that `text` names in `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason it names none, with the ways to write one.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    if text == Self::ACTOR {
      return Ok(Self::Actor);
    }

    if let Some(objects) = scope.objects
      && let Ok(raw) = text.parse::<u64>()
    {
      return Self::read_object(raw, objects);
    }

    match scope.find_field(text) {
      Some(ExpressionType::Entity) => return Ok(Self::Field(Arc::from(text))),
      Some(r#type) => {
        return Err(format!(
          "'{text}' is a {}, no entity: {}",
          r#type.get_name(),
          Self::describe_all(scope)
        ));
      }
      None => {}
    }

    match scope.facts.find_fact(text) {
      Some(ExpressionFact {
        id,
        r#type: ExpressionType::Entity,
      }) => Ok(Self::Fact(id)),
      Some(_) => Err(format!(
        "the fact '{text}' holds no entity: {}",
        Self::describe_all(scope)
      )),
      None if scope.facts.is_refused(text) => Err(Self::describe_refused(text)),
      None => {
        if let Some(problem) = scope.describe_elsewhere(text) {
          return Err(problem);
        }

        let advice: String = scope
          .facts
          .find_closest_fact(text)
          .filter(|closest| {
            scope
              .facts
              .find_fact(closest)
              .is_some_and(|fact| fact.r#type == ExpressionType::Entity)
          })
          .map(|closest| format!("; did you mean '{closest}'?"))
          .unwrap_or_default();

        Err(format!("'{text}' is no entity: {}{advice}", Self::describe_all(scope)))
      }
    }
  }

  /// Returns the entity now, or `None` when there is none.
  pub fn find(&self, values: &dyn ExpressionValues, fields: &ExpressionFields) -> Option<ObjectId> {
    match self {
      Self::Actor => values.get_actor(),
      Self::Field(field) => fields.get_entity(field),
      Self::Fact(fact) => match values.get(*fact) {
        Some(ExpressionValue::Entity(entity)) => Some(entity),
        _ => None,
      },
      Self::Object(object) => Some(*object),
    }
  }

  fn read_object(raw: u64, objects: &ObjectRegistry) -> Result<Self, String> {
    objects
      .find_by_raw(raw)
      .map(Self::Object)
      .ok_or_else(|| format!("the game has no object {raw}"))
  }

  /// Returns the reason the fact `name`, whose definition was refused, cannot be read.
  pub(crate) fn describe_refused(name: &str) -> String {
    format!("the definition of the fact '{name}' has an error of its own")
  }

  /// Returns the ways to write an entity in `scope`, as advice.
  pub(crate) fn describe_all(scope: ExpressionScope<'_>) -> String {
    let objects: &str = if scope.objects.is_some() {
      "an object's id, "
    } else {
      ""
    };

    format!("write {objects}{} or a fact that holds one", Self::list_words(scope))
  }

  /// Returns the words that name an entity in `scope`, quoted: `'subject', 'actor'`.
  pub(crate) fn list_words(scope: ExpressionScope<'_>) -> String {
    let fields = scope
      .fields
      .iter()
      .filter(|field| field.r#type == ExpressionType::Entity)
      .map(|field| &*field.name);
    let own: Option<&str> = (scope.has_subject && !fields.clone().any(|name| name == ExpressionField::SUBJECT))
      .then_some(ExpressionField::SUBJECT);

    own
      .into_iter()
      .chain(fields)
      .chain([Self::ACTOR])
      .map(|word| format!("'{word}'"))
      .collect::<Vec<String>>()
      .join(", ")
  }
}
