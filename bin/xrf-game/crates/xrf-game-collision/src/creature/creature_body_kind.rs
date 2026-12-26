use xrf_game_definition::DefinitionKind;

/// The kind of creature body definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureBodyKind;

impl DefinitionKind for CreatureBodyKind {
  const NAME: &'static str = "creature_body";
}
