use xrf_game_definition::DefinitionKind;

/// The kind of creature health definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureHealthKind;

impl DefinitionKind for CreatureHealthKind {
  const NAME: &'static str = "creature_health";
}
