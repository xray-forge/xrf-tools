use xrf_game_definition::Definition;

/// How a weapon's bullets fly and hit, before the round's own factors.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponBullet {
  /// How fast they leave the muzzle.
  #[field(min = 0, unit = "metres a second")]
  pub speed: f32,
  /// How far they fly at most.
  #[field(min = 0, unit = "metres")]
  pub distance: f32,
  /// The share of health a hit takes, at the hardest difficulty and in anyone's hands but the player's.
  #[field(min = 0)]
  pub hit_power: f32,
  /// The player's hit power at the easiest difficulty; without it, `hit_power`.
  #[field(min = 0)]
  pub novice_hit_power: Option<f32>,
  /// The player's hit power at the second difficulty; without it, `hit_power`.
  #[field(min = 0)]
  pub stalker_hit_power: Option<f32>,
  /// The player's hit power at the third difficulty; without it, `hit_power`.
  #[field(min = 0)]
  pub veteran_hit_power: Option<f32>,
  /// The push a hit gives.
  #[field(min = 0)]
  pub impulse: f32,
  /// On what its rounds pierce.
  #[field(default = 1.0, min = 0)]
  pub armor_piercing_factor: f32,
  /// The chance that one meeting the player from afar hits.
  #[field(default = 1.0, min = 0, max = 1)]
  pub hit_probability: f32,
}
