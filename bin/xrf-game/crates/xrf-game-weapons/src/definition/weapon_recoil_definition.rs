use xrf_game_definition::Definition;

/// View recoil of a weapon's shots.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponRecoilDefinition {
  /// Speed the view sinks back at.
  #[field(min = 0, unit = "degrees a second")]
  pub relax_speed: f32,
  /// Climb of a shot.
  #[field(unit = "degrees")]
  pub dispersion: f32,
  /// Climb added for each later shot of a pull.
  #[field(default = 0.0, unit = "degrees")]
  pub dispersion_increment: f32,
  /// Share of a climb always taken. The rest is drawn at random.
  #[field(default = 0.7, min = 0)]
  pub dispersion_fraction: f32,
  /// Greatest climb of all shots together.
  #[field(min = 0, unit = "degrees")]
  pub max_vertical: f32,
  /// Greatest swing to either side of all shots together.
  #[field(min = 0, unit = "degrees")]
  pub max_horizontal: f32,
  /// Swing of a shot to either side at the greatest climb.
  #[field(unit = "degrees")]
  pub step_horizontal: f32,
  /// Whether the view sinks back after the shots. Otherwise it stays where they left it.
  #[field(default = true)]
  pub is_returning: bool,
}
