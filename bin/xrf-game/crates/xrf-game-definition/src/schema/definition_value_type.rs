use xrf_text::EditDistance;

use crate::schema::definition_choice_value::DefinitionChoiceValue;

/// What one text of a definition holds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DefinitionValueType {
  /// A number, a fraction allowed.
  Number,
  /// A whole number from 0.
  Whole,
  /// Three numbers split by commas, such as a position or a colour.
  Vector,
  /// `true` or `false`.
  Flag,
  Text,
  /// One of these words.
  Choice(&'static [DefinitionChoiceValue]),
  /// A number, or one of these words in its place.
  NumberOrChoice(&'static [DefinitionChoiceValue]),
  /// The name of a definition of this kind.
  Reference(&'static str),
}

impl DefinitionValueType {
  /// Returns the words it takes, each with what it means; none for a type that takes any other text.
  pub fn get_choices(&self) -> &'static [DefinitionChoiceValue] {
    match self {
      Self::Choice(choices) | Self::NumberOrChoice(choices) => choices,
      _ => &[],
    }
  }

  /// Returns why `text` is none of a choice's words, naming the one it is a typo of, else all of them.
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
