use xrf_game_definition::Definition;

/// Aiming of a weapon down its sights.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct WeaponAim {
  /// Whether the weapon can be aimed.
  #[field(default = true)]
  pub is_enabled: bool,
  /// Time the hands take to cover about 0.9 of the way to the sights or back.
  #[field(default = 0.25, min = 0, unit = "seconds")]
  pub hands_time: f32,
}
