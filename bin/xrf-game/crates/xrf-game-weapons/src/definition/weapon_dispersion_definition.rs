use xrf_game_definition::Definition;

use crate::definition::holder_dispersion_factors::HolderDispersionFactors;

/// Dispersion of a weapon's shots.
#[derive(Clone, Debug, Definition, PartialEq)]
pub struct WeaponDispersionDefinition {
  /// Dispersion of the weapon at full condition.
  #[field(min = 0, unit = "degrees")]
  pub base: f32,
  /// Multiple of `base` added at full wear.
  #[field(default = 0.0, min = 0)]
  pub worn_factor: f32,
  /// Time the crosshair takes to open by one radian.
  #[field(default = 5.91, min = 0, unit = "seconds")]
  pub crosshair_time: f32,
  /// Factors on the holder's own dispersion.
  pub holder: HolderDispersionFactors,
}
