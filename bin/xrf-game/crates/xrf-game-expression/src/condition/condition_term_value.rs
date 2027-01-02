use std::fmt::{self, Display, Formatter};

use xrf_game_objects::ObjectId;

use crate::values::expression_value::ExpressionValue;

/// Value that a term of a condition read, written as text only when a person asks for it.
#[derive(Clone, Debug, PartialEq)]
pub enum ConditionTermValue {
  /// Nothing, as a fact that names no definition or a field that holds nobody.
  None,
  Boolean(bool),
  Integer(i32),
  Number(f32),
  /// Name of a definition.
  Definition(String),
  Object(ObjectId),
  /// Two values compared, when both are read.
  Pair {
    held: Box<Self>,
    other: Box<Self>,
  },
  /// Number that a `chance` compares.
  Draw(f64),
}

impl From<Option<ExpressionValue<'_>>> for ConditionTermValue {
  fn from(value: Option<ExpressionValue<'_>>) -> Self {
    match value {
      None => Self::None,
      Some(ExpressionValue::Boolean(value)) => Self::Boolean(value),
      Some(ExpressionValue::Integer(value)) => Self::Integer(value),
      Some(ExpressionValue::Number(value)) => Self::Number(value),
      Some(ExpressionValue::Definition(name)) => Self::Definition(String::from(name)),
      Some(ExpressionValue::Object(object)) => Self::Object(object),
    }
  }
}

impl Display for ConditionTermValue {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::None => formatter.write_str("none"),
      Self::Boolean(value) => value.fmt(formatter),
      Self::Integer(value) => value.fmt(formatter),
      Self::Number(value) => value.fmt(formatter),
      Self::Definition(name) => name.fmt(formatter),
      Self::Object(object) => object.fmt(formatter),
      Self::Pair { held, other } => write!(formatter, "{held} and {other}"),
      Self::Draw(draw) => write!(formatter, "{draw:.3}"),
    }
  }
}
