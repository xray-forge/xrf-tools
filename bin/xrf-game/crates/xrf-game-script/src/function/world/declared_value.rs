use xrf_game_definition::{DefinitionValue, DefinitionValueType};
use xrf_game_expression::{ExpressionEntity, ExpressionScope};

/// Value given to a fact or to a field of an event, as a definition writes it. The declaration of what it is given to
/// tells its type.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DeclaredValue {
  pub(crate) text: String,
  /// Entity that the text names where it is written, if it names one.
  pub(crate) entity: Option<ExpressionEntity>,
}

impl DeclaredValue {
  /// Text that stands for no entity.
  pub(crate) const NONE: &'static str = "none";
}

impl DefinitionValue for DeclaredValue {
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
