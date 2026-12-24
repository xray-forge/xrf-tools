/// One word a choice takes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DefinitionChoiceValue {
  pub name: &'static str,
  /// What choosing it means, for a person.
  pub help: &'static str,
}
