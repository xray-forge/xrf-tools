use serde::Serialize;
use xrf_game_contract::SoundDefinitionKind;
use xrf_game_definition::{Definition, DefinitionReference};

use crate::explosion::explosion_blast::ExplosionBlast;
use crate::explosion::explosion_fragments::ExplosionFragments;
use crate::explosion::explosion_kind::ExplosionKind;
use crate::explosion::explosion_light::ExplosionLight;

/// Explosion of a grenade, a gas tank and the like (`CExplosive::Load`). It has at least a blast or fragments.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ExplosionKind)]
pub struct ExplosionDefinition {
  /// Particles of the explosion, which stay where it went off.
  pub particles: Option<String>,
  /// Sound of the explosion, which creatures hear as they hear a shot.
  pub sound: Option<DefinitionReference<SoundDefinitionKind>>,
  /// Light of the explosion; without it, none.
  pub light: Option<ExplosionLight>,
  /// Blast wave, which hits every body in reach at once; without it, none.
  pub blast: Option<ExplosionBlast>,
  /// Fragments, which fly as bullets; without them, none.
  pub fragments: Option<ExplosionFragments>,
}
