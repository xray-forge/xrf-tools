use xrf_game_definition::DefinitionKind;

/// Kind of creature definitions, which entities refer to.
#[derive(Clone, Copy, Debug)]
pub struct CreatureKind;

impl DefinitionKind for CreatureKind {
  const NAME: &'static str = "creature";
}
