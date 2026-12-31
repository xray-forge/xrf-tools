use serde::Serialize;
use xrf_game_contract::{DamageTypeKind, EntityKind};
use xrf_game_definition::{Definition, DefinitionReference};

use crate::definition::ammo_kind::AmmoKind;

/// Effect of a round on a shot, as X-Ray's `CCartridge`. Each factor multiplies the weapon's own value.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = AmmoKind)]
pub struct AmmoDefinition {
  /// Entity of the projectile that the round launches in place of bullets, which then has its own flight and explosion.
  pub projectile: Option<DefinitionReference<EntityKind>>,
  /// Damage type of its bullets; without it, they hurt nobody.
  pub damage_type: Option<DefinitionReference<DamageTypeKind>>,
  /// Factor on the flight distance.
  #[field(default = 1.0, min = 0)]
  pub distance_factor: f32,
  /// Factor on the dispersion.
  #[field(default = 1.0, min = 0)]
  pub dispersion_factor: f32,
  /// Factor on the view climb of a shot.
  #[field(default = 1.0, min = 0)]
  pub camera_dispersion_factor: f32,
  /// Factor on the hit power.
  #[field(default = 1.0, min = 0)]
  pub hit_factor: f32,
  /// Factor on the impulse of a hit.
  #[field(default = 1.0, min = 0)]
  pub impulse_factor: f32,
  /// Factor on the bullet speed.
  #[field(default = 1.0, min = 0)]
  pub speed_factor: f32,
  /// Factor on the condition a shot wears off.
  #[field(default = 1.0, min = 0)]
  pub wear_factor: f32,
  /// Piercing strength against armour and material resistance.
  #[field(default = 0.0, min = 0)]
  pub armor_piercing: f32,
  /// Bullets fired by one round.
  #[field(default = 1)]
  pub pellets: u32,
  /// Whether the bullets may ricochet.
  #[field(default = true)]
  pub is_ricochet_allowed: bool,
  /// Whether a holder with unlimited ammo loads this round without a box.
  #[field(default = true)]
  pub can_be_unlimited: bool,
}

impl Default for AmmoDefinition {
  /// Creates a round that changes nothing, the same as a definition without fields.
  fn default() -> Self {
    Self {
      projectile: None,
      damage_type: None,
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
