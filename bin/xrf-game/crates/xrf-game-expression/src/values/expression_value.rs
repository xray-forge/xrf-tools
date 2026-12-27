use std::fmt::{self, Display, Formatter};

use xrf_game_objects::ObjectId;

/// Value of a fact.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpressionValue<'a> {
  Boolean(bool),
  Integer(i32),
  /// Name of a definition.
  Definition(&'a str),
  Entity(ObjectId),
}

impl Display for ExpressionValue<'_> {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Boolean(value) => value.fmt(formatter),
      Self::Integer(value) => value.fmt(formatter),
      Self::Definition(name) => name.fmt(formatter),
      Self::Entity(entity) => entity.fmt(formatter),
    }
  }
}
