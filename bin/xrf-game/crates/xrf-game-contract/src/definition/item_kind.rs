use xrf_game_definition::DefinitionKind;

/// The kind of item definitions, each named as the section its item is made of.
#[derive(Clone, Copy, Debug)]
pub struct ItemKind;

impl DefinitionKind for ItemKind {
  const NAME: &'static str = "item";
}
