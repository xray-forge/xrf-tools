use serde::Serialize;
use xrf_game_definition::{DefinitionValue, DefinitionValueType};

use crate::attribute::attribute_registry::AttributeRegistry;

/// Name of an attribute as a definition file writes it: a built-in one, or one that the game's definitions make.
///
/// `AttributeRegistry::resolve` returns the attribute, once the game has declared every one of them.
#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct AttributeName(String);

impl AttributeName {
  pub fn new(name: &str) -> Self {
    Self(String::from(name))
  }

  pub fn as_str(&self) -> &str {
    &self.0
  }
}

impl DefinitionValue for AttributeName {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::OpenChoice(AttributeRegistry::list_choices())
  }

  fn parse(text: &str) -> Result<Self, String> {
    String::parse(text).map(Self)
  }
}
