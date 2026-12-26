use xrf_game_definition::DefinitionKind;

/// The kind of creature stagger definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureStaggerKind;

impl DefinitionKind for CreatureStaggerKind {
  const NAME: &'static str = "creature_stagger";
}
