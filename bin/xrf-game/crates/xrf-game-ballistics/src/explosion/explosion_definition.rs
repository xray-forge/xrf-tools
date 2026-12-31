use serde::Serialize;
use xrf_game_definition::Definition;

use crate::explosion::explosion_blast::ExplosionBlast;
use crate::explosion::explosion_fragments::ExplosionFragments;
use crate::explosion::explosion_kind::ExplosionKind;

/// Explosion of a grenade, a gas tank and the like (`CExplosive::Load`). It has at least one of its parts.
#[derive(Clone, Debug, Definition, PartialEq, Serialize)]
#[definition(kind = ExplosionKind)]
pub struct ExplosionDefinition {
  /// Blast wave, which hits every body in reach at once; without it, none.
  pub blast: Option<ExplosionBlast>,
  /// Fragments, which fly as bullets; without them, none.
  pub fragments: Option<ExplosionFragments>,
}
