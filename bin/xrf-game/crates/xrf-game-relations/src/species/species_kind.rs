use xrf_game_definition::DefinitionKind;

/// Kind of species definitions.
#[derive(Clone, Copy, Debug)]
pub struct SpeciesKind;

impl DefinitionKind for SpeciesKind {
  const NAME: &'static str = "species";
}
