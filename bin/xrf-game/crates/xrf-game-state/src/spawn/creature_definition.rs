use xrf_game_behaviour::{CreatureAttackKind, CreaturePerceptionKind, CreatureStaggerKind};
use xrf_game_collision::CreatureBodyKind;
use xrf_game_contract::CreatureType;
use xrf_game_definition::{Definition, DefinitionReference};
use xrf_game_health::{CreatureHealthKind, HitImmunitiesKind};
use xrf_game_inventory::{CreatureInventoryKind, LoadoutKind};
use xrf_game_navigation::CreatureLocomotionKind;

use crate::spawn::creature_kind::CreatureKind;

/// Creature definition; each part is a definition that several creatures can share.
#[derive(Clone, Debug, Definition)]
#[definition(kind = CreatureKind)]
pub struct CreatureDefinition {
  /// Type of the creature, by which systems choose their rules for it.
  pub(crate) r#type: CreatureType,
  /// Health, bleeding and healing; without it, nothing harms the creature.
  pub(crate) health: Option<DefinitionReference<CreatureHealthKind>>,
  /// Multiplier of each kind of hit; without it, every hit counts in full.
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
  /// How it carries items; without it, the creature holds none and nobody searches its body.
  pub(crate) inventory: Option<DefinitionReference<CreatureInventoryKind>>,
  /// Items it starts with, beside those of its character and of its place in the world. A new game may choose other
  /// items for the player.
  pub(crate) loadout: Option<DefinitionReference<LoadoutKind>>,
}
