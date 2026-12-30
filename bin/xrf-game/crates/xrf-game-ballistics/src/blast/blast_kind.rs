use xrf_game_definition::DefinitionKind;

/// Definition kind of blasts, each shared by the entities that explode with it.
#[derive(Clone, Copy, Debug)]
pub struct BlastKind;

impl DefinitionKind for BlastKind {
  const NAME: &'static str = "blast";
}
