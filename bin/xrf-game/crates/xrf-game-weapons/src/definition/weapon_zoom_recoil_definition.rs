use xrf_game_definition::Definition;

/// What is different of a weapon's recoil down the sights: what is left out is as from the hip.
#[derive(Clone, Debug, Default, Definition, PartialEq)]
pub struct WeaponZoomRecoilDefinition {
  /// How fast the view sinks back.
  #[field(min = 0, unit = "degrees a second")]
  pub relax_speed: Option<f32>,
  /// How far a shot climbs.
  #[field(unit = "degrees")]
  pub dispersion: Option<f32>,
  /// How much further each later shot of a pull climbs.
  #[field(unit = "degrees")]
  pub dispersion_increment: Option<f32>,
  /// The share of a climb always taken, the rest drawn at random.
  #[field(min = 0)]
  pub dispersion_fraction: Option<f32>,
  /// How far shots climb in all.
  #[field(min = 0, unit = "degrees")]
  pub max_vertical: Option<f32>,
  /// How far they swing to either side in all.
  #[field(min = 0, unit = "degrees")]
  pub max_horizontal: Option<f32>,
  /// How far a shot swings to either side at the most climb.
  #[field(unit = "degrees")]
  pub step_horizontal: Option<f32>,
}
