use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer};
use xrf_game_objects::ObjectId;
use xrf_game_serialization::StateSerialize;

use crate::value::fact_type::FactType;

/// Value of a fact.
#[derive(Clone, Debug, Eq, PartialEq, StateSerialize)]
pub enum FactValue {
  #[state(tag = 0)]
  Boolean(bool),
  #[state(tag = 1)]
  Integer(i32),
  /// Name of a definition of the fact's kind.
  #[state(tag = 2)]
  Definition(Option<String>),
  #[state(tag = 3)]
  Object(Option<ObjectId>),
}

impl Display for FactValue {
  /// Formats the value as a definition file or a command writes it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Boolean(value) => value.fmt(formatter),
      Self::Integer(value) => value.fmt(formatter),
      Self::Definition(Some(name)) => name.fmt(formatter),
      Self::Object(Some(object)) => object.fmt(formatter),
      Self::Definition(None) | Self::Object(None) => FactType::NONE.fmt(formatter),
    }
  }
}

impl Serialize for FactValue {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}
