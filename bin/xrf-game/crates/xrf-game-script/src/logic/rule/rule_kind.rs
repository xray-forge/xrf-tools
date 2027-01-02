use xrf_game_definition::DefinitionKind;

/// Kind of rule definitions.
#[derive(Clone, Copy, Debug)]
pub struct RuleKind;

impl DefinitionKind for RuleKind {
  const NAME: &'static str = "rule";

  const IS_LOGIC: bool = true;
}
