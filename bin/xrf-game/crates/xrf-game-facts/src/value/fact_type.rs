use std::fmt::{self, Display, Formatter};

use serde::{Serialize, Serializer};
use xrf_game_definition::{DefinitionChoiceValue, DefinitionValue, DefinitionValueType};
use xrf_game_expression::ExpressionType;

use crate::value::fact_value::FactValue;

/// Type of a fact's value.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub enum FactType {
  /// `true` or `false`, as an info portion the actor has or lacks.
  #[default]
  Boolean,
  /// Whole number, which may be below 0.
  Integer,
  /// Object of the game by its id, or `none`.
  Object,
  /// Name of a definition of this kind, or `none`.
  Definition(String),
}

impl FactType {
  /// Text of a definition or an object that is none.
  pub(crate) const NONE: &'static str = "none";

  const WORDS: &'static [DefinitionChoiceValue] = &[
    DefinitionChoiceValue {
      name: "boolean",
      help: "`true` or `false`.",
    },
    DefinitionChoiceValue {
      name: "integer",
      help: "A whole number, which may be below 0.",
    },
    DefinitionChoiceValue {
      name: "object",
      help: "An object of the game, or `none`.",
    },
    DefinitionChoiceValue {
      name: "definition(entity)",
      help: "The name of a definition of the kind in brackets, any kind, or `none`.",
    },
  ];

  /// Returns the type a condition compares the fact by.
  pub(crate) fn to_expression_type(&self) -> ExpressionType {
    match self {
      Self::Boolean => ExpressionType::Boolean,
      Self::Integer => ExpressionType::Integer,
      Self::Object => ExpressionType::Object,
      Self::Definition(_) => ExpressionType::Definition,
    }
  }

  /// Returns the kind of the definitions its values name, if they name any.
  pub(crate) fn get_kind(&self) -> Option<&str> {
    match self {
      Self::Definition(kind) => Some(kind),
      _ => None,
    }
  }

  /// Returns the value of a fact that declares no default.
  pub(crate) fn get_empty(&self) -> FactValue {
    match self {
      Self::Boolean => FactValue::Boolean(false),
      Self::Integer => FactValue::Integer(0),
      Self::Object => FactValue::Object(None),
      Self::Definition(_) => FactValue::Definition(None),
    }
  }

  /// Returns whether `value` is of this type. Whether a named definition exists is not checked.
  pub(crate) fn takes(&self, value: &FactValue) -> bool {
    matches!(
      (self, value),
      (Self::Boolean, FactValue::Boolean(_))
        | (Self::Integer, FactValue::Integer(_))
        | (Self::Object, FactValue::Object(_))
        | (Self::Definition(_), FactValue::Definition(_))
    )
  }

  /// Reads `text` as a value of this type. No text gives an object: `WorldFacts::set_object` takes one of the game.
  /// Whether a named definition exists is not checked.
  ///
  /// # Errors
  ///
  /// Returns the reason it is none, phrased with the field as its subject.
  pub(crate) fn parse_value(&self, text: &str) -> Result<FactValue, String> {
    match self {
      Self::Boolean => bool::parse(text).map(FactValue::Boolean),
      Self::Integer => i32::parse(text).map(FactValue::Integer),
      Self::Definition(_) => Ok(FactValue::Definition((text != Self::NONE).then(|| String::from(text)))),
      Self::Object if text == Self::NONE => Ok(FactValue::Object(None)),
      Self::Object => Err(format!(
        "'{text}' is not '{}', the only text a fact that holds an object takes, as an id belongs to one game",
        Self::NONE
      )),
    }
  }
}

impl DefinitionValue for FactType {
  fn describe() -> DefinitionValueType {
    DefinitionValueType::OpenChoice(Self::WORDS)
  }

  fn parse(text: &str) -> Result<Self, String> {
    let kind: Option<&str> = text
      .strip_prefix("definition(")
      .and_then(|rest| rest.strip_suffix(')'))
      .map(str::trim);

    match (text, kind) {
      ("boolean", _) => Ok(Self::Boolean),
      ("integer", _) => Ok(Self::Integer),
      ("object", _) => Ok(Self::Object),
      (_, Some(kind)) if !kind.is_empty() => Ok(Self::Definition(String::from(kind))),
      _ => Err(format!(
        "'{text}' is no type of a fact: write 'boolean', 'integer', 'object' or 'definition(<kind>)', as in \
         'definition(entity)'"
      )),
    }
  }
}

impl Display for FactType {
  /// Formats the type as a definition file writes it.
  fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
    match self {
      Self::Boolean => formatter.write_str("boolean"),
      Self::Integer => formatter.write_str("integer"),
      Self::Object => formatter.write_str("object"),
      Self::Definition(kind) => write!(formatter, "definition({kind})"),
    }
  }
}

impl Serialize for FactType {
  fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
    serializer.collect_str(self)
  }
}
