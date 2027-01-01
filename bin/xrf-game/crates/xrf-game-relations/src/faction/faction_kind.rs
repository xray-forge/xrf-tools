use xrf_game_definition::DefinitionKind;

/// Kind of faction definitions.
#[derive(Clone, Copy, Debug)]
pub struct FactionKind;

impl DefinitionKind for FactionKind {
  const NAME: &'static str = "faction";
}
