use std::ops::Bound;

use serde::Serialize;
use xrf_game_definition::{
  DefinitionBounds, DefinitionChoiceValue, DefinitionNumberType, DefinitionValue, DefinitionValueType,
};

/// Number of uses of a new item.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemUses {
  /// Limited number of uses, at least one.
  Limited(u8),
  /// Unlimited uses, so the item is never spent.
  Unlimited,
}

impl ItemUses {
  /// Uses that a limited number of them takes.
  const BOUNDS: DefinitionBounds = DefinitionBounds {
    min: Bound::Included(1.0),
    max: Bound::Included(u8::MAX as f64),
  };
}

impl DefinitionValue for ItemUses {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::NumberOrChoice {
      number: DefinitionNumberType::U8,
      bounds: Self::BOUNDS,
      choices: &[DefinitionChoiceValue {
        name: "unlimited",
        help: "Unlimited uses, so the item is never spent",
      }],
    }
  }

  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "unlimited" => Ok(Self::Unlimited),
      _ => text
        .parse()
        .ok()
        .filter(|uses| Self::BOUNDS.contains_stored(f32::from(*uses)))
        .map(Self::Limited)
        .ok_or_else(|| format!("'{text}' is neither a whole number {} nor 'unlimited'", Self::BOUNDS)),
    }
  }
}
