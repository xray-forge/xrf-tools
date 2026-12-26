use xrf_game_definition::Definition;

/// View recoil while aiming. A value left out is the same as from the hip.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponZoomRecoilDefinition {
  /// Speed the view sinks back at.
  #[field(min = 0, unit = "degrees a second")]
  pub relax_speed: Option<f32>,
  /// Climb of a shot.
  #[field(unit = "degrees")]
  pub dispersion: Option<f32>,
  /// Climb added for each later shot of a pull.
  #[field(unit = "degrees")]
  pub dispersion_increment: Option<f32>,
  /// Share of a climb always taken. The rest is drawn at random.
  #[field(min = 0)]
  pub dispersion_fraction: Option<f32>,
  /// Greatest climb of all shots together.
  #[field(min = 0, unit = "degrees")]
  pub max_vertical: Option<f32>,
  /// Greatest swing to either side of all shots together.
  #[field(min = 0, unit = "degrees")]
  pub max_horizontal: Option<f32>,
  /// Swing of a shot to either side at the greatest climb.
  #[field(unit = "degrees")]
  pub step_horizontal: Option<f32>,
}
