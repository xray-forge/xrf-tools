/// Word of a choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefinitionChoiceValue {
  pub name: &'static str,
  /// Meaning of the word, for a person.
  pub help: &'static str,
}
