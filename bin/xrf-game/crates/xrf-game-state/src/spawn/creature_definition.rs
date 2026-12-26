use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::{CreatureHealthKind, HitImmunitiesKind};

use crate::spawn::creature_kind::CreatureKind;

/// A creature: what it is made of, each part a definition that creatures alike in it share.
#[derive(Clone, Debug, Definition)]
#[definition(kind = CreatureKind)]
pub(crate) struct CreatureDefinition {
  /// How it takes hits, bleeds and heals.
  pub(crate) health: DefinitionReference<CreatureHealthKind>,
  /// What each kind of hit is multiplied by; without it, every kind is taken whole.
  pub(crate) immunities: Option<DefinitionReference<HitImmunitiesKind>>,
}
