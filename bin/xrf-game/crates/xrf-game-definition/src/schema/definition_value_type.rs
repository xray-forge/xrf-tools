use xrf_game_expression::{ExpressionRead, ExpressionScope, ExpressionType};
use xrf_math::glam::Vec3;
use xrf_text::EditDistance;

use crate::read::definition_value::DefinitionValue;
use crate::schema::definition_bounds::DefinitionBounds;
use crate::schema::definition_choice_value::DefinitionChoiceValue;
use crate::schema::definition_number_type::DefinitionNumberType;

/// Type of a value written as one text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DefinitionValueType {
  Number(DefinitionNumberType),
  /// Three numbers split by commas, such as a position or a colour.
  Vector,
  /// `true` or `false`.
  Flag,
  Text,
  /// One of these words.
  Choice(&'static [DefinitionChoiceValue]),
  /// One of these words, or a name that the game's definitions make.
  OpenChoice(&'static [DefinitionChoiceValue]),
  /// Number within `bounds`, or one of the words.
  NumberOrChoice {
    number: DefinitionNumberType,
    bounds: DefinitionBounds,
    choices: &'static [DefinitionChoiceValue],
  },
  /// Name of a definition of this kind.
  Reference(&'static str),
  /// Condition over the game's facts and functions.
  Condition,
  /// Object: `actor`, `event.killer`, `fact.guide` or `object.zat_guide`.
  Object,
}

impl DefinitionValueType {
  /// Returns the words this type takes, empty for a type without words.
  pub fn get_choices(&self) -> &'static [DefinitionChoiceValue] {
    match self {
      Self::Choice(choices) | Self::OpenChoice(choices) | Self::NumberOrChoice { choices, .. } => choices,
      _ => &[],
    }
  }

  /// Returns whether `left` and `right` read into the same value, comparing numbers by value rather than by spelling.
  pub(crate) fn is_same(&self, left: &str, right: &str) -> bool {
    match self {
      Self::Number(_) | Self::NumberOrChoice { .. } => match (f32::parse(left), f32::parse(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => left == right,
      },
      Self::Vector => matches!((Vec3::parse(left), Vec3::parse(right)), (Ok(left), Ok(right)) if left == right),
      Self::Flag
      | Self::Text
      | Self::Choice(_)
      | Self::OpenChoice(_)
      | Self::Reference(_)
      | Self::Condition
      | Self::Object => left == right,
    }
  }

  /// Returns the reason that `read`, written as `text`, gives no value of this type in `scope`, if it gives none.
  pub(crate) fn find_read_problem(
    &self,
    read: &ExpressionRead,
    text: &str,
    scope: ExpressionScope<'_>,
  ) -> Option<String> {
    let given: ExpressionType = read.get_type();
    let (is_taken, wanted): (bool, String) = match self {
      Self::Number(number) if number.is_whole() => (given == ExpressionType::Integer, String::from("a whole number")),
      Self::Number(_) => (
        matches!(given, ExpressionType::Integer | ExpressionType::Number),
        String::from("a number"),
      ),
      Self::Flag => (given == ExpressionType::Boolean, String::from("a boolean")),
      Self::Reference(kind) => (
        read.find_kind(scope) == Some(*kind),
        format!("the name of a definition of the kind '{kind}'"),
      ),
      Self::Text => (given == ExpressionType::Text, String::from("a text")),
      _ => (false, String::from("what is written out")),
    };

    (!is_taken).then(|| {
      let given: String = match read.find_kind(scope) {
        Some(kind) => format!("definition({kind})"),
        None => String::from(given.get_name()),
      };

      format!("'{text}' is of the type '{given}', and {wanted} stands here")
    })
  }

  /// Returns the reason `text` is none of a choice's words, naming the closest word, or all of them when none is close.
  pub fn describe_mismatch(&self, text: &str) -> String {
    let Self::Choice(values) = self else {
      return format!("'{text}' is no value of this field");
    };
    let names: Vec<&str> = values.iter().map(|value| value.name).collect();

    match EditDistance::find_closest(text, names.iter().copied()) {
      Some(closest) => format!("'{text}' is no choice; did you mean '{closest}'?"),
      None => format!("'{text}' is none of {}", names.join(", ")),
    }
  }
}
