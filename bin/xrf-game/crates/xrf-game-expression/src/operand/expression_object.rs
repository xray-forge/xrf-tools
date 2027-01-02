use std::sync::Arc;

use xrf_game_objects::{ObjectId, ObjectRegistry};

use crate::names::expression_field::ExpressionField;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_read::ExpressionRead;
use crate::values::expression_fields::ExpressionFields;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

/// Object of the game as a text names it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpressionObject {
  /// The player's: `actor`.
  Actor,
  /// Object that this field of the event holds: `event.killer`.
  Event(Arc<str>),
  /// Object that the state machine runs for: `param.subject`.
  Subject,
  /// Object that it was started with, by what reads it: `param.giver`.
  Parameter(Arc<str>),
  /// Object that the fact of this number holds: `fact.guide`.
  Fact(u32),
  /// Object that has this name in the world, its story id: `object.zat_guide`.
  Named(Arc<str>),
  /// Object of this id. A definition never names one, as an id belongs to one game.
  Id(ObjectId),
}

impl ExpressionObject {
  pub(crate) const ACTOR: &'static str = "actor";

  /// Returns whether it is whom or what the event or the state machine is about.
  pub fn is_subject(&self) -> bool {
    match self {
      Self::Subject => true,
      Self::Event(field) => &**field == ExpressionField::SUBJECT,
      _ => false,
    }
  }

  /// Returns the name it has in the world, if `self` names it by that.
  pub fn get_name(&self) -> Option<&str> {
    match self {
      Self::Named(name) => Some(name),
      _ => None,
    }
  }

  /// Returns the field of the event that holds it, if one does.
  pub(crate) fn get_field(&self) -> Option<&str> {
    match self {
      Self::Event(name) => Some(name),
      _ => None,
    }
  }

  /// Returns the number of the fact that holds it, if one does.
  pub(crate) fn get_fact(&self) -> Option<u32> {
    match self {
      Self::Fact(fact) => Some(*fact),
      _ => None,
    }
  }

  /// Reads the object that `text` names in `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason it names none, with the ways to write one.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    if let Some(objects) = scope.objects
      && let Ok(raw) = text.parse::<u64>()
    {
      return Self::read_id(raw, objects).map(Self::Id);
    }

    if text.parse::<f64>().is_ok() {
      return Err(format!("'{text}' is no object: {}", Self::describe_all(scope)));
    }

    match ExpressionRead::read(text, scope)? {
      ExpressionRead::Object(object) => Ok(object),
      other => Err(format!(
        "'{text}' is {}, no object: {}",
        other.get_type().describe(),
        Self::describe_all(scope)
      )),
    }
  }

  /// Returns the object now, or `None` when there is none.
  pub fn find(&self, values: &dyn ExpressionValues, fields: &ExpressionFields) -> Option<ObjectId> {
    match self {
      Self::Actor => values.get_actor(),
      Self::Event(field) | Self::Parameter(field) => fields.get_object(field),
      // An event that wakes a state machine for its subject is about that subject.
      Self::Subject => fields.get_subject(),
      Self::Fact(fact) => match values.get(*fact) {
        Some(ExpressionValue::Object(object)) => Some(object),
        _ => None,
      },
      Self::Named(name) => values.find_object(name),
      Self::Id(object) => Some(*object),
    }
  }

  /// Returns the ways to write an object in `scope`, as advice.
  pub(crate) fn describe_all(scope: ExpressionScope<'_>) -> String {
    let id: Option<&str> = scope.objects.map(|_| "an object's id");
    let subject: Option<&str> = scope.has_subject.then_some("'param.subject'");
    let fields = scope
      .fields
      .iter()
      .filter(|field| field.r#type == ExpressionType::Object)
      .map(|field| format!("'event.{}'", field.name));
    let ways: Vec<String> = id
      .into_iter()
      .chain(subject)
      .map(String::from)
      .chain(fields)
      .chain([String::from("'actor'")])
      .collect();

    format!(
      "write {}, a fact as 'fact.<name>' or a placed object as 'object.<name>'",
      ways.join(", ")
    )
  }

  fn read_id(raw: u64, objects: &ObjectRegistry) -> Result<ObjectId, String> {
    objects
      .find_by_raw(raw)
      .ok_or_else(|| format!("the game has no object {raw}"))
  }
}
