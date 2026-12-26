use xrf_game_definition::DefinitionKind;

/// Kind of creature stagger definitions, each shared by the creatures that name it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureStaggerKind;

impl DefinitionKind for CreatureStaggerKind {
  const NAME: &'static str = "creature_stagger";
}
