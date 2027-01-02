use xrf_game_definition::DefinitionKind;

/// Kind of fact definitions, which conditions and actions refer to.
#[derive(Clone, Copy, Debug)]
pub struct FactKind;

impl DefinitionKind for FactKind {
  const NAME: &'static str = "fact";

  const IS_LOGIC: bool = true;
}
