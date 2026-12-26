use xrf_game_behaviour::{CreatureAttackKind, CreaturePerceptionKind, CreatureStaggerKind};
use xrf_game_collision::CreatureBodyKind;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::{CreatureHealthKind, HitImmunitiesKind};
use xrf_game_navigation::CreatureLocomotionKind;

use crate::spawn::creature_kind::CreatureKind;

/// A creature: what it is made of, each part a definition that creatures alike in it share.
#[derive(Clone, Debug, Definition)]
#[definition(kind = CreatureKind)]
pub(crate) struct CreatureDefinition {
  /// How it takes hits, bleeds and heals; without it, nothing harms it.
  pub(crate) health: Option<DefinitionReference<CreatureHealthKind>>,
  /// What each kind of hit is multiplied by; without it, every kind is taken whole.
  pub(crate) immunities: Option<DefinitionReference<HitImmunitiesKind>>,
  /// The body it stands in; without it, others walk through it.
  pub(crate) body: Option<DefinitionReference<CreatureBodyKind>>,
  /// What it notices and remembers; without it, it notices nothing. The player's is not used.
  pub(crate) perception: Option<DefinitionReference<CreaturePerceptionKind>>,
  /// How hits wear it down until it staggers; without it, it never does.
  pub(crate) stagger: Option<DefinitionReference<CreatureStaggerKind>>,
  /// How it attacks with its body; without it, it attacks with a firearm.
  pub(crate) attack: Option<DefinitionReference<CreatureAttackKind>>,
  /// How fast it moves and turns; without it, it stays where it is. The player's is not used.
  pub(crate) locomotion: Option<DefinitionReference<CreatureLocomotionKind>>,
}
