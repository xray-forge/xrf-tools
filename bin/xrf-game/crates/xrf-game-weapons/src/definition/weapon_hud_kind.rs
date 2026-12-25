use xrf_game_definition::DefinitionKind;

/// The kind of first-person weapon definitions, each named by the weapons drawn by it.
#[derive(Clone, Copy, Debug)]
pub struct WeaponHudKind;

impl DefinitionKind for WeaponHudKind {
  const NAME: &'static str = "weapon_hud";
}
