use std::sync::Arc;

use crate::names::expression_fact::ExpressionFact;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_object::ExpressionObject;
use crate::operand::expression_source::ExpressionSource;
use crate::values::expression_field_value::ExpressionFieldValue;
use crate::values::expression_fields::ExpressionFields;
use crate::values::expression_value::ExpressionValue;
use crate::values::expression_values::ExpressionValues;

/// Value read while the game plays, as a text writes it: `fact.robbed`, `event.killer`, `actor`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ExpressionRead {
  /// Fact that holds no object.
  Fact(ExpressionFact),
  /// Field of the event that holds no object.
  Field(Arc<str>, ExpressionType),
  /// Parameter that holds no object, by what reads it: `param.price`.
  Parameter(Arc<str>, ExpressionType),
  Object(ExpressionObject),
}

impl ExpressionRead {
  /// Returns whether `text` reads a value rather than names something.
  pub fn is_read(text: &str) -> bool {
    text == ExpressionObject::ACTOR || ExpressionSource::split(text).is_some()
  }

  /// Reads what `text` stands for in `scope`.
  ///
  /// # Errors
  ///
  /// Returns the reason it reads nothing there, with what to write where that is known.
  pub fn read(text: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    if text == ExpressionObject::ACTOR {
      return Ok(Self::Object(ExpressionObject::Actor));
    }

    let (source, name) = ExpressionSource::split(text).ok_or_else(|| Self::describe_name(text, scope))?;

    match source {
      ExpressionSource::Fact => Self::read_fact(name, scope),
      ExpressionSource::Event => match scope.find_field(name) {
        Some(ExpressionType::Object) => Ok(Self::Object(ExpressionObject::Event(Arc::from(name)))),
        Some(r#type) => Ok(Self::Field(Arc::from(name), r#type)),
        None => Err(scope.describe_missing_field(name)),
      },
      ExpressionSource::Parameter if scope.has_subject && name == ExpressionField::SUBJECT => {
        Ok(Self::Object(ExpressionObject::Subject))
      }
      ExpressionSource::Parameter => match scope.find_parameter(text) {
        Some(parameter) if parameter.r#type == ExpressionType::Object => {
          Ok(Self::Object(ExpressionObject::Parameter(Arc::clone(&parameter.text))))
        }
        Some(parameter) => Ok(Self::Parameter(Arc::clone(&parameter.text), parameter.r#type)),
        None => Err(scope.describe_missing_parameter(text)),
      },
      ExpressionSource::Object if name.is_empty() => Err(format!("'{text}' names no object")),
      ExpressionSource::Object => Ok(Self::Object(ExpressionObject::Named(Arc::from(name)))),
    }
  }

  pub fn get_type(&self) -> ExpressionType {
    match self {
      Self::Fact(fact) => fact.r#type,
      Self::Field(_, r#type) | Self::Parameter(_, r#type) => *r#type,
      Self::Object(_) => ExpressionType::Object,
    }
  }

  /// Returns the kind of the definition that it names, if it names one.
  pub fn find_kind<'s>(&self, scope: ExpressionScope<'s>) -> Option<&'s str> {
    match self {
      Self::Fact(fact) => scope.facts.find_definition_kind(fact.id),
      Self::Parameter(text, _) => scope.find_parameter(text)?.kind.as_deref(),
      _ => None,
    }
  }

  /// Returns the object it names, if it names one.
  pub fn get_object(&self) -> Option<&ExpressionObject> {
    match self {
      Self::Object(object) => Some(object),
      _ => None,
    }
  }

  /// Returns the field of the event that it reads, if it reads one.
  pub fn get_field(&self) -> Option<&str> {
    match self {
      Self::Fact(_) | Self::Parameter(..) => None,
      Self::Field(name, _) => Some(name),
      Self::Object(object) => object.get_field(),
    }
  }

  /// Returns whether it reads what a quest was started with.
  pub(crate) fn is_parameter(&self) -> bool {
    matches!(self, Self::Parameter(..) | Self::Object(ExpressionObject::Parameter(_)))
  }

  /// Returns the number of the fact it reads, if it reads one.
  pub(crate) fn get_fact(&self) -> Option<u32> {
    match self {
      Self::Fact(fact) => Some(fact.id),
      Self::Field(..) | Self::Parameter(..) => None,
      Self::Object(object) => object.get_fact(),
    }
  }

  /// Returns the value now, or `None` when there is none. A text has none, as no condition compares it.
  pub(crate) fn find<'v>(
    &self,
    values: &'v dyn ExpressionValues,
    fields: &'v ExpressionFields,
  ) -> Option<ExpressionValue<'v>> {
    match self {
      Self::Fact(fact) => values.get(fact.id),
      Self::Field(name, _) | Self::Parameter(name, _) => match fields.get(name)? {
        ExpressionFieldValue::Number(value) => Some(ExpressionValue::Number(*value)),
        ExpressionFieldValue::Integer(value) => Some(ExpressionValue::Integer(*value)),
        ExpressionFieldValue::Definition(value) => Some(ExpressionValue::Definition(value)),
        ExpressionFieldValue::Boolean(value) => Some(ExpressionValue::Boolean(*value)),
        ExpressionFieldValue::Object(value) => Some(ExpressionValue::Object(*value)),
        ExpressionFieldValue::Text(_) => None,
      },
      Self::Object(object) => object.find(values, fields).map(ExpressionValue::Object),
    }
  }

  /// Returns the value now as a definition writes it, or `None` when there is none.
  pub fn find_text(&self, values: &dyn ExpressionValues, fields: &ExpressionFields) -> Option<String> {
    match self {
      Self::Field(name, _) | Self::Parameter(name, _) => fields.get(name).map(ToString::to_string),
      _ => self.find(values, fields).map(|value| value.to_string()),
    }
  }

  fn read_fact(name: &str, scope: ExpressionScope<'_>) -> Result<Self, String> {
    if scope.facts.is_refused(name) {
      return Err(format!("the definition of the fact '{name}' has an error of its own"));
    }

    match scope.facts.find_fact(name) {
      Some(ExpressionFact {
        id,
        r#type: ExpressionType::Object,
      }) => Ok(Self::Object(ExpressionObject::Fact(id))),
      Some(fact) => Ok(Self::Fact(fact)),
      None => {
        let advice: String = scope
          .facts
          .find_closest_fact(name)
          .map(|closest| format!("; did you mean 'fact.{closest}'?"))
          .unwrap_or_default();

        Err(format!("no definition declares a fact '{name}'{advice}"))
      }
    }
  }

  /// Returns the reason the name `text` reads nothing in `scope`, with the text that reads what has this name.
  fn describe_name(text: &str, scope: ExpressionScope<'_>) -> String {
    let meant: Option<String> = if scope.find_field(text).is_some() {
      Some(format!("write 'event.{text}' to read what the event tells"))
    } else if scope.has_subject && text == ExpressionField::SUBJECT {
      Some(format!("write 'param.{text}' for what the state machine runs for"))
    } else if scope.facts.find_fact(text).is_some() {
      Some(format!("write 'fact.{text}' to read the fact"))
    } else {
      None
    };

    match meant {
      Some(meant) => format!("'{text}' is a name here: {meant}"),
      None => {
        format!("'{text}' is a name, which reads nothing: a value starts with 'fact.', 'event.', 'param.' or 'object.'")
      }
    }
  }
}
