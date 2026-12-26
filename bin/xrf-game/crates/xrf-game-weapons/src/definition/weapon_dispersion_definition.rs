use xrf_game_definition::Definition;

use crate::definition::holder_dispersion_factors::HolderDispersionFactors;

/// How wide a weapon's shots scatter.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponDispersionDefinition {
  /// How wide it scatters by itself, at full condition.
  #[field(min = 0, unit = "degrees")]
  pub base: f32,
  /// How many times `base` is added once it is fully worn.
  #[field(default = 0.0, min = 0)]
  pub worn_factor: f32,
  /// How long the crosshair takes to open by a radian.
  #[field(default = 5.91, min = 0, unit = "seconds")]
  pub crosshair_time: f32,
  /// What it makes of its holder's own dispersion.
  pub holder: HolderDispersionFactors,
}
