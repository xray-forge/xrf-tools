use xrf_game_definition::DefinitionKind;

/// The kind of armour definitions, each named as the item it is.
#[derive(Clone, Copy, Debug)]
pub struct ArmorKind;

impl DefinitionKind for ArmorKind {
  const NAME: &'static str = "armor";
}
