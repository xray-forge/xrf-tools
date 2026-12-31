use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_facts::FactKind;

/// Fact a new game starts with.
#[derive(Clone, Debug, Definition, Eq, PartialEq)]
pub struct NewGameFactDefinition {
  /// Fact to set.
  pub fact: DefinitionReference<FactKind>,
  /// Value of the fact, as the fact's definition writes its default. A boolean without one is true.
  pub value: Option<String>,
}
