use xrf_game_definition::DefinitionKind;

/// Definition kind of weapons. Each definition is named as the item that fires by it.
#[derive(Clone, Copy, Debug)]
pub struct WeaponDefinitionKind;

impl DefinitionKind for WeaponDefinitionKind {
  const NAME: &'static str = "weapon";
}
