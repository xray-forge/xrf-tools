use xrf_game_definition::Definition;

/// How a weapon's shots climb and swing the player's view.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponRecoilDefinition {
  /// How fast the view sinks back.
  #[field(min = 0, unit = "degrees a second")]
  pub relax_speed: f32,
  /// How far a shot climbs.
  #[field(unit = "degrees")]
  pub dispersion: f32,
  /// How much further each later shot of a pull climbs.
  #[field(default = 0.0, unit = "degrees")]
  pub dispersion_increment: f32,
  /// The share of a climb always taken, the rest drawn at random.
  #[field(default = 0.7, min = 0)]
  pub dispersion_fraction: f32,
  /// How far shots climb in all.
  #[field(min = 0, unit = "degrees")]
  pub max_vertical: f32,
  /// How far they swing to either side in all.
  #[field(min = 0, unit = "degrees")]
  pub max_horizontal: f32,
  /// How far a shot swings to either side at the most climb.
  #[field(unit = "degrees")]
  pub step_horizontal: f32,
  /// Whether the view sinks back after the shots, rather than staying where they left it.
  #[field(default = true)]
  pub is_returning: bool,
}
