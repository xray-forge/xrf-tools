use serde::{Deserialize, Serialize};

use crate::description::field::game_value_description::GameValueDescription;

/// Shape of a field's contents. It is written as the member `shape`, with the shape's own members beside it. A
/// parameter of a script function holds values, never parts.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "lowercase")]
pub enum GameFieldShape {
  /// One value: `rate = 570`.
  Value { value: GameValueDescription },
  /// Values split by commas: `modes = single, automatic`.
  List { value: GameValueDescription },
  /// Fields under the field's name: `fire.rate = 570`.
  Part {
    /// First path of the part among the kind's parts.
    part: String,
    /// Whether the part is absent when none of its fields is written. Otherwise it is there with their defaults.
    #[serde(rename = "optional")]
    is_optional: bool,
  },
  /// Parts in a list, each under its number from 1: `changes.1.amount = 0.5`.
  Records {
    /// First path of the part among the kind's parts.
    part: String,
  },
  /// Values under names of their own: `fields.scanner = actor`.
  #[serde(rename = "named_values")]
  NamedValues { value: GameValueDescription },
  /// Values under the names of definitions: `protection.burn = 0.1`.
  #[serde(rename = "reference_values")]
  ReferenceValues {
    /// Kind of the definitions.
    kind: String,
    value: GameValueDescription,
  },
  /// Parts under names of their own: `states.closed.final = true`.
  Map {
    /// First path of the part among the kind's parts.
    part: String,
  },
}

impl GameFieldShape {
  /// Returns the field's value, or each of its values; `None` when it holds parts.
  pub fn get_value(&self) -> Option<&GameValueDescription> {
    match self {
      Self::Value { value }
      | Self::List { value }
      | Self::NamedValues { value }
      | Self::ReferenceValues { value, .. } => Some(value),
      Self::Part { .. } | Self::Records { .. } | Self::Map { .. } => None,
    }
  }
}
