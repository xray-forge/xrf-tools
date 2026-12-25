use xrf_game_definition::DefinitionKind;

/// The kind of weapon definitions, each named as the item that fires by it.
#[derive(Clone, Copy, Debug)]
pub struct WeaponDefinitionKind;

impl DefinitionKind for WeaponDefinitionKind {
  const NAME: &'static str = "weapon";
}
