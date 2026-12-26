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
  /// Share of health a hit takes, at the hardest difficulty and for every holder but the player.
  #[field(min = 0)]
  pub hit_power: f32,
  /// Hit power of the player at the easiest difficulty. Defaults to `hit_power`.
  #[field(min = 0)]
  pub novice_hit_power: Option<f32>,
  /// Hit power of the player at the second difficulty. Defaults to `hit_power`.
  #[field(min = 0)]
  pub stalker_hit_power: Option<f32>,
  /// Hit power of the player at the third difficulty. Defaults to `hit_power`.
  #[field(min = 0)]
  pub veteran_hit_power: Option<f32>,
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
