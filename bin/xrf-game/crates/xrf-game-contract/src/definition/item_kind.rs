use xrf_game_definition::DefinitionKind;

/// Kind of item definitions, each named after the section of its item.
#[derive(Clone, Copy, Debug)]
pub struct ItemKind;

impl DefinitionKind for ItemKind {
  const NAME: &'static str = "item";
}
