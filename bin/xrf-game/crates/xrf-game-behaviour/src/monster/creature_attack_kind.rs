use xrf_game_definition::DefinitionKind;

/// The kind of creature attack definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureAttackKind;

impl DefinitionKind for CreatureAttackKind {
  const NAME: &'static str = "creature_attack";
}
