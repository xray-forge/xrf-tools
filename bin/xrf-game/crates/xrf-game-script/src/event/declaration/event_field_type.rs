use serde::{Serialize, Serializer};
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};
use xrf_game_expression::ExpressionType;

/// Type of an event's field, as a definition writes it: `object`, or `?object` for one that may hold nothing.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EventFieldType {
  pub r#type: ExpressionType,
  pub is_optional: bool,
}

impl EventFieldType {
  const WORDS: &'static [DefinitionChoiceValue] = &[
    DefinitionChoiceValue {
      name: "object",
      help: "An object of the game, such as a creature, an item or a volume.",
    },
    DefinitionChoiceValue {
      name: "number",
      help: "A number, whole or with a fraction.",
    },
    DefinitionChoiceValue {
      name: "text",
      help: "A text, which script handlers read and no condition does.",
    },
    DefinitionChoiceValue {
      name: "boolean",
      help: "`true` or `false`.",
    },
    DefinitionChoiceValue {
      name: "?object",
      help: "An object, or nothing.",
    },
    DefinitionChoiceValue {
      name: "?number",
      help: "A number, or nothing.",
    },
    DefinitionChoiceValue {
      name: "?text",
      help: "A text, or nothing.",
    },
    DefinitionChoiceValue {
      name: "?boolean",
      help: "`true`, `false` or nothing.",
    },
  ];

  const TYPES: [ExpressionType; 4] = [
    ExpressionType::Object,
    ExpressionType::Number,
    ExpressionType::Text,
    ExpressionType::Boolean,
  ];
}

impl DefinitionValue for EventFieldType {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::Choice(Self::WORDS)
  }

  fn parse(text: &str) -> Result<Self, String> {
    let (word, is_optional): (&str, bool) = match text.strip_prefix('?') {
      Some(word) => (word, true),
      None => (text, false),
    };

    Self::TYPES
      .into_iter()
      .find(|r#type| r#type.get_name() == word)
      .map(|r#type| Self { r#type, is_optional })
      .ok_or_else(|| {
        format!(
          "'{text}' is no type of a field: write 'object', 'number', 'text' or 'boolean', with '?' before it when it \
           may hold nothing"
        )
      })
  }
}

impl Serialize for EventFieldType {
  /// Writes the word, from which it was read.
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    let optional: &str = if self.is_optional { "?" } else { "" };

    serializer.collect_str(&format_args!("{optional}{}", self.r#type.get_name()))
  }
}
