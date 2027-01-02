use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};
use xrf_game_expression::{ExpressionParameter, ExpressionType};

/// Type of a quest's parameter, as a definition writes it: `object`, or `?object` for one that may be none.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuestParameterType {
  r#type: ExpressionType,
  /// Kind of the definitions it names, if it names any.
  kind: Option<String>,
  is_optional: bool,
}

impl QuestParameterType {
  const TYPES: [ExpressionType; 5] = [
    ExpressionType::Object,
    ExpressionType::Integer,
    ExpressionType::Number,
    ExpressionType::Text,
    ExpressionType::Boolean,
  ];

  const WORDS: &'static [DefinitionChoiceValue] = &[
    DefinitionChoiceValue {
      name: "object",
      help: "An object of the game, such as a creature or an item. The quest is cancelled if it leaves the game.",
    },
    DefinitionChoiceValue {
      name: "definition(entity)",
      help: "The name of a definition of the kind in brackets, any kind.",
    },
    DefinitionChoiceValue {
      name: "integer",
      help: "A whole number, which may be below 0.",
    },
    DefinitionChoiceValue {
      name: "number",
      help: "A number, whole or with a fraction.",
    },
    DefinitionChoiceValue {
      name: "text",
      help: "A text, such as the name of a volume.",
    },
    DefinitionChoiceValue {
      name: "boolean",
      help: "`true` or `false`.",
    },
    DefinitionChoiceValue {
      name: "?object",
      help: "An object, or `none`. Each of the types may have the `?`.",
    },
  ];

  /// Returns the parameter `name` of this type.
  pub(crate) fn to_parameter(&self, name: &str) -> ExpressionParameter {
    ExpressionParameter {
      text: ExpressionParameter::write_text(name).into(),
      r#type: self.r#type,
      kind: self.kind.clone(),
      is_optional: self.is_optional,
    }
  }
}

impl DefinitionValue for QuestParameterType {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::OpenChoice(Self::WORDS)
  }

  fn parse(text: &str) -> Result<Self, String> {
    let (word, is_optional): (&str, bool) = match text.strip_prefix('?') {
      Some(word) => (word, true),
      None => (text, false),
    };
    let kind: Option<&str> = word
      .strip_prefix("definition(")
      .and_then(|rest| rest.strip_suffix(')'))
      .map(str::trim)
      .filter(|kind| !kind.is_empty());
    let r#type: Option<ExpressionType> = match kind {
      Some(_) => Some(ExpressionType::Definition),
      None => Self::TYPES.into_iter().find(|r#type| r#type.get_name() == word),
    };

    r#type
      .map(|r#type| Self {
        r#type,
        kind: kind.map(String::from),
        is_optional,
      })
      .ok_or_else(|| {
        format!(
          "'{text}' is no type of a parameter: write 'object', 'definition(<kind>)', 'integer', 'number', 'text' or \
           'boolean', with '?' before it when it may be none"
        )
      })
  }
}
