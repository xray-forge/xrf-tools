use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_game_expression::{ExpressionEntity, ExpressionScope};

/// Value to set a fact to, as a definition writes it. The type of the fact tells whether it is a text or an entity.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FactSetting {
  pub(crate) text: String,
  /// Entity that the text names where it is written, if it names one.
  pub(crate) entity: Option<ExpressionEntity>,
}

impl FactSetting {
  /// Text that sets a fact to no entity.
  pub(crate) const NONE: &'static str = "none";

  /// Creates the value that `text` writes, which names no entity.
  pub fn of_text(text: &str) -> Self {
    Self {
      text: String::from(text),
      entity: None,
    }
  }
}

impl DefinitionValue for FactSetting {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Text
  }

  fn parse(text: &str) -> Result<Self, String> {
    Self::parse_in(text, None)
  }

  fn parse_in(text: &str, scope: Option<ExpressionScope<'_>>) -> Result<Self, String> {
    let text: String = String::parse(text)?;

    Ok(Self {
      // A fact may have the name `none` too.
      entity: scope
        .filter(|_| text != Self::NONE)
        .and_then(|scope| ExpressionEntity::read(&text, scope).ok()),
      text,
    })
  }
}
