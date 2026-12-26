use xrf_game_definition::DefinitionKind;

/// Definition kind of first-person weapon huds. Weapons name the hud that draws them.
#[derive(Clone, Copy, Debug)]
pub struct WeaponHudKind;

impl DefinitionKind for WeaponHudKind {
  const NAME: &'static str = "weapon_hud";
}
