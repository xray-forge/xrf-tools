use xrf_game_definition::DefinitionKind;

/// Kind of entity definitions, each named after the section of its objects.
#[derive(Clone, Copy, Debug)]
pub struct EntityKind;

impl DefinitionKind for EntityKind {
  const NAME: &'static str = "entity";
}
