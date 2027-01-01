use xrf_game_behaviour::{CreatureAttackKind, CreaturePerceptionKind, CreatureStaggerKind};
use xrf_game_collision::CreatureBodyKind;
use xrf_game_contract::CreatureType;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::{CreatureHealthKind, HitImmunitiesKind};
use xrf_game_navigation::CreatureLocomotionKind;
use xrf_game_relations::SpeciesKind;

use crate::spawn::creature_kind::CreatureKind;

/// Creature definition; each part is a definition that several creatures can share.
#[derive(Clone, Debug, Definition)]
#[definition(kind = CreatureKind)]
pub struct CreatureDefinition {
  /// Type of the creature, by which systems choose their rules for it.
  pub(crate) r#type: CreatureType,
  /// Species, by which it and others regard each other unless both are people, whom factions judge; without it, neither
  /// side takes the other for friend or foe.
  pub(crate) species: Option<DefinitionReference<SpeciesKind>>,
  /// Health, bleeding and healing; without it, nothing harms the creature.
  pub(crate) health: Option<DefinitionReference<CreatureHealthKind>>,
  /// Multiplier of the hits of each damage type; without it, every hit counts in full.
  pub(crate) immunities: Option<DefinitionReference<HitImmunitiesKind>>,
  /// Body shape; without it, others walk through the creature.
  pub(crate) body: Option<DefinitionReference<CreatureBodyKind>>,
  /// Senses and memory; without it, the creature notices nothing. Unused for the player.
  pub(crate) perception: Option<DefinitionReference<CreaturePerceptionKind>>,
  /// Stagger by hits; without it, the creature never staggers.
  pub(crate) stagger: Option<DefinitionReference<CreatureStaggerKind>>,
  /// Attack with the body; without it, the creature attacks with a firearm.
  pub(crate) attack: Option<DefinitionReference<CreatureAttackKind>>,
  /// Movement and turning speeds; without it, the creature stays in place. Unused for the player.
  pub(crate) locomotion: Option<DefinitionReference<CreatureLocomotionKind>>,
}
