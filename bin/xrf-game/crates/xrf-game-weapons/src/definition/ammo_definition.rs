use serde::Serialize;
use xrf_game_definition::Definition;

use crate::definition::ammo_kind::AmmoKind;

/// What a round does to the shot of the weapon firing it, X-Ray's `CCartridge`: each factor is on the weapon's own
/// value.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = AmmoKind)]
pub struct AmmoDefinition {
  /// On how far its bullets fly.
  #[field(default = 1.0, min = 0)]
  pub distance_factor: f32,
  /// On how wide they scatter.
  #[field(default = 1.0, min = 0)]
  pub dispersion_factor: f32,
  /// On how far a shot climbs the view.
  #[field(default = 1.0, min = 0)]
  pub camera_dispersion_factor: f32,
  /// On the hit power.
  #[field(default = 1.0, min = 0)]
  pub hit_factor: f32,
  /// On the push a hit gives.
  #[field(default = 1.0, min = 0)]
  pub impulse_factor: f32,
  /// On the speed of its bullets.
  #[field(default = 1.0, min = 0)]
  pub speed_factor: f32,
  /// On the condition a shot wears off.
  #[field(default = 1.0, min = 0)]
  pub wear_factor: f32,
  /// What it pierces, against a material's resistance and armour.
  #[field(default = 0.0, min = 0)]
  pub armor_piercing: f32,
  /// Bullets a round fires.
  #[field(default = 1)]
  pub pellets: u32,
  /// Whether its bullets may ricochet.
  #[field(default = true)]
  pub is_ricochet_allowed: bool,
  /// Whether a holder with unlimited ammo loads it from nothing.
  #[field(default = true)]
  pub can_be_unlimited: bool,
}

impl Default for AmmoDefinition {
  /// A round changing nothing, as a definition with no field reads.
  fn default() -> Self {
    Self {
      distance_factor: 1.0,
      dispersion_factor: 1.0,
      camera_dispersion_factor: 1.0,
      hit_factor: 1.0,
      impulse_factor: 1.0,
      speed_factor: 1.0,
      wear_factor: 1.0,
      armor_piercing: 0.0,
      pellets: 1,
      is_ricochet_allowed: true,
      can_be_unlimited: true,
    }
  }
}
