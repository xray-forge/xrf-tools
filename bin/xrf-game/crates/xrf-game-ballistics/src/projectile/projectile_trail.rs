use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::projectile::projectile_light::ProjectileLight;

/// Particles, light and sound that a projectile takes with it, over its whole flight or while its engine burns.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
pub struct ProjectileTrail {
  /// Particles that it leaves, pointing backwards. The living ones die out after it.
  pub particles: Option<String>,
  /// Distance behind its centre at which the particles start.
  #[field(default = 0.0, min = 0, max = 100, unit = "metres")]
  pub particles_offset: f32,
  /// Light it gives; without it, none.
  pub light: Option<ProjectileLight>,
  /// Sound it makes, looped, one recording of each layer. Creatures do not hear it.
  pub sound: Option<DefinitionReference<SoundDefinitionKind>>,
}
