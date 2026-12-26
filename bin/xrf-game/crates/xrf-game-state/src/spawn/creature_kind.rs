use xrf_game_definition::DefinitionKind;

/// Kind of creature definitions, each named after the section of its creature.
#[derive(Clone, Copy, Debug)]
pub struct CreatureKind;

impl DefinitionKind for CreatureKind {
  const NAME: &'static str = "creature";
}
