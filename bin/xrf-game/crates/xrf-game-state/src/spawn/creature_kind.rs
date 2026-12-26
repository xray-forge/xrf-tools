use xrf_game_definition::DefinitionKind;

/// The kind of creature definitions, each named as the section its creature is made of.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CreatureKind;

impl DefinitionKind for CreatureKind {
  const NAME: &'static str = "creature";
}
