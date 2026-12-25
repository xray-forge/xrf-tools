use xrf_game_definition::Definition;

/// How a weapon is aimed down its sights.
#[derive(Clone, Copy, Debug, Definition, PartialEq)]
pub struct WeaponAim {
  /// Whether it can be.
  #[field(default = true)]
  pub is_enabled: bool,
  /// How long the hands take about two fifths of the way to the sights, and back.
  #[field(default = 0.25, min = 0, unit = "seconds")]
  pub hands_time: f32,
}
