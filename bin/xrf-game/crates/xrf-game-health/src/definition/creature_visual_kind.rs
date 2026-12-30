use xrf_game_definition::DefinitionKind;

/// Definition kind of what a visual gives the stalkers that wear it, named after the visual
/// ([`CreatureVisualDefinition::get_name_of`](crate::CreatureVisualDefinition::get_name_of)).
#[derive(Clone, Copy, Debug)]
pub struct CreatureVisualKind;

impl DefinitionKind for CreatureVisualKind {
  const NAME: &'static str = "creature_visual";
}
