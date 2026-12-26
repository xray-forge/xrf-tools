use xrf_game_definition::DefinitionKind;

/// The kind of creature locomotion definitions, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureLocomotionKind;

impl DefinitionKind for CreatureLocomotionKind {
  const NAME: &'static str = "creature_locomotion";
}
