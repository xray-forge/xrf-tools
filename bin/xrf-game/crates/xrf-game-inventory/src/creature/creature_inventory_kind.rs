use xrf_game_definition::DefinitionKind;

/// Definition kind of creature inventories, each shared by the creatures naming it.
#[derive(Clone, Copy, Debug)]
pub struct CreatureInventoryKind;

impl DefinitionKind for CreatureInventoryKind {
  const NAME: &'static str = "creature_inventory";
}
