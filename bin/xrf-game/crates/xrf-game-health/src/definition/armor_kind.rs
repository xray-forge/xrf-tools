use xrf_game_definition::DefinitionKind;

/// Definition kind of armour. Each definition is named as its item.
#[derive(Clone, Copy, Debug)]
pub struct ArmorKind;

impl DefinitionKind for ArmorKind {
  const NAME: &'static str = "armor";
}
