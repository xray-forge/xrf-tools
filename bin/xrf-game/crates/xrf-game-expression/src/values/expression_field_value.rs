use std::fmt::{self, Display, Formatter};
use std::sync::Arc;

use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::names::expression_type::ExpressionType;

/// Value of a field, kept with what it was given to.
#[derive(Clone, Debug, PartialEq, StateSerialize)]
pub enum ExpressionFieldValue {
  #[state(tag = 0)]
  Object(ObjectId),
  #[state(tag = 1)]
  Number(f32),
  #[state(tag = 2)]
  Text(Arc<str>),
  #[state(tag = 3)]
  Boolean(bool),
  #[state(tag = 4)]
  Integer(i32),
  /// Name of a definition.
  #[state(tag = 5)]
  Definition(Arc<str>),
}

impl ExpressionFieldValue {
  /// Returns the type of a field that takes it.
  pub fn get_type(&self) -> ExpressionType {
    match self {
      Self::Object(_) => ExpressionType::Object,
      Self::Number(_) => ExpressionType::Number,
      Self::Text(_) => ExpressionType::Text,
      Self::Boolean(_) => ExpressionType::Boolean,
      Self::Integer(_) => ExpressionType::Integer,
      Self::Definition(_) => ExpressionType::Definition,
    }
  }
}

impl Display for ExpressionFieldValue {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Object(value) => value.fmt(formatter),
      Self::Number(value) => value.fmt(formatter),
      Self::Text(value) | Self::Definition(value) => value.fmt(formatter),
      Self::Boolean(value) => value.fmt(formatter),
      Self::Integer(value) => value.fmt(formatter),
    }
  }
}
