use serde::Serialize;
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};

/// Number of uses of a new item.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemUses {
  /// Limited number of uses, at least one.
  Limited(u8),
  /// Unlimited uses, so the item is never spent.
  Unlimited,
}

impl DefinitionValue for ItemUses {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::NumberOrChoice(&[DefinitionChoiceValue {
      name: "unlimited",
      help: "No use takes any, so the item is never spent",
    }])
  }

  fn parse(text: &str) -> Result<Self, String> {
    match text {
      "unlimited" => Ok(Self::Unlimited),
      _ => text
        .parse()
        .ok()
        .filter(|uses| *uses > 0)
        .map(Self::Limited)
        .ok_or_else(|| {
          format!(
            "'{text}' is neither a whole number from 1 to {} nor 'unlimited'",
            u8::MAX
          )
        }),
    }
  }
}
