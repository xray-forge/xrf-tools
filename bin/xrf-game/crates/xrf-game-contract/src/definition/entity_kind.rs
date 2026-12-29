use xrf_game_definition::DefinitionKind;

/// Kind of entity definitions, which say what the objects of the world are. Whatever makes, finds or counts objects
/// names one.
#[derive(Clone, Copy, Debug)]
pub struct EntityKind;

impl DefinitionKind for EntityKind {
  const NAME: &'static str = "entity";
}
