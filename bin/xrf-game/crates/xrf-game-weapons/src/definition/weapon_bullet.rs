use xrf_game_definition::Definition;

/// Flight and hit values of a weapon's bullets, before the factors of the round.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponBullet {
  /// Speed at the muzzle.
  #[field(min = 0, unit = "metres a second")]
  pub speed: f32,
  /// Greatest flight distance.
  #[field(min = 0, unit = "metres")]
  pub distance: f32,
  /// Share of health a hit takes. What the player deals is multiplied by the game's difficulty.
  #[field(min = 0)]
  pub hit_power: f32,
  /// Impulse of a hit.
  #[field(min = 0)]
  pub impulse: f32,
  /// Factor on the armour piercing of the rounds.
  #[field(default = 1.0, min = 0)]
  pub armor_piercing_factor: f32,
  /// Chance that a bullet meeting the player from afar hits.
  #[field(default = 1.0, min = 0, max = 1)]
  pub hit_probability: f32,
}
