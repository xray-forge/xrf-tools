use xrf_game_definition::DefinitionKind;

/// The kind of creature perception definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreaturePerceptionKind;

impl DefinitionKind for CreaturePerceptionKind {
  const NAME: &'static str = "creature_perception";
}
