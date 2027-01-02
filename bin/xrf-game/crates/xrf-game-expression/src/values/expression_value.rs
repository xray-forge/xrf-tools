use std::fmt::{self, Display, Formatter};

use xrf_game_objects::ObjectId;

/// Value of a fact, or the answer of a function.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ExpressionValue<'a> {
  Boolean(bool),
  Integer(i32),
  Number(f32),
  /// Name of a definition.
  Definition(&'a str),
  Object(ObjectId),
}

impl ExpressionValue<'_> {
  /// Returns the number it is, whole or not, without loss.
  pub(crate) fn as_number(self) -> Option<f64> {
    match self {
      Self::Integer(value) => Some(f64::from(value)),
      Self::Number(value) => Some(f64::from(value)),
      _ => None,
    }
  }
}

impl Display for ExpressionValue<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Boolean(value) => value.fmt(formatter),
      Self::Integer(value) => value.fmt(formatter),
      Self::Number(value) => value.fmt(formatter),
      Self::Definition(name) => name.fmt(formatter),
      Self::Object(object) => object.fmt(formatter),
    }
  }
}
