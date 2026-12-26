use serde::Serialize;
use xrf_game_definition::Definition;

/// How a firearm scales its holder's own dispersion, each a factor on the holder's. xray16: `CWeapon::m_pdm`.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct HolderDispersionFactors {
  /// Standing still.
  #[field(default = 1.0)]
  pub base: f32,
  /// By how fast it moves.
  #[field(default = 1.0)]
  pub velocity: f32,
  /// By moving fast.
  #[field(default = 1.0)]
  pub acceleration: f32,
  /// By crouching.
  #[field(default = 1.0)]
  pub crouch: f32,
  /// By crouching without moving fast.
  #[field(default = 1.0)]
  pub crouch_still: f32,
  /// Firing rounds of several pellets.
  #[field(default = 1.0)]
  pub buckshot: f32,
}

impl Default for HolderDispersionFactors {
  fn default() -> Self {
    Self {
      base: 1.0,
      velocity: 1.0,
      acceleration: 1.0,
      crouch: 1.0,
      crouch_still: 1.0,
      buckshot: 1.0,
    }
  }
}
