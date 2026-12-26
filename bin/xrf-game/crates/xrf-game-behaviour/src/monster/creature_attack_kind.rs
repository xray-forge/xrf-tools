use xrf_game_definition::DefinitionKind;

/// Kind of creature attack definitions, each shared by the creatures that name it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureAttackKind;

impl DefinitionKind for CreatureAttackKind {
  const NAME: &'static str = "creature_attack";
}
